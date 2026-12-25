// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Text the system converts: code page bytes to and from Unicode, and indirect strings
//! (`@file.dll,-123`) read from a module's string table.

use std::path::{Component, Path, Prefix};

use windows::Win32::Globalization::{
    MULTI_BYTE_TO_WIDE_CHAR_FLAGS, MultiByteToWideChar, WideCharToMultiByte,
};
use windows::core::PCSTR;

/// `bytes` in code page `page`.
pub fn decode(bytes: &[u8], page: u32) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    let flags = MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0);
    // SAFETY: pure conversion; without a buffer the call only returns the length.
    let len = unsafe { MultiByteToWideChar(page, flags, bytes, None) };
    let Ok(len) = usize::try_from(len) else {
        return String::from_utf8_lossy(bytes).into_owned();
    };
    let mut buf = vec![0u16; len];
    // SAFETY: pure conversion into a buffer of the length asked for.
    let n = unsafe { MultiByteToWideChar(page, flags, bytes, Some(&mut buf)) };
    buf.truncate(usize::try_from(n).unwrap_or(0));
    String::from_utf16_lossy(&buf)
}

/// `text` in code page `page`; `None` if a character has no place in it.
pub fn encode(text: &str, page: u32) -> Option<Vec<u8>> {
    let wide: Vec<u16> = text.encode_utf16().collect();
    if wide.is_empty() {
        return Some(Vec::new());
    }
    let mut lossy = windows::core::BOOL(0);
    // SAFETY: pure conversion; without a buffer the call only returns the length.
    let len = unsafe { WideCharToMultiByte(page, 0, &wide, None, PCSTR::null(), None) };
    let len = usize::try_from(len).ok().filter(|&n| n > 0)?;
    let mut out = vec![0u8; len];
    // SAFETY: pure conversion into a buffer of the length asked for; the flag pointer is valid
    // for the call.
    let n = unsafe {
        WideCharToMultiByte(
            page,
            0,
            &wide,
            Some(&mut out),
            PCSTR::null(),
            Some(&raw mut lossy),
        )
    };
    out.truncate(usize::try_from(n).ok()?);
    (!lossy.as_bool()).then_some(out)
}

/// Whether the file an indirect string names is on another computer or a device path, not on a
/// drive: `@\\server\a.dll,-1`, `@{\\server\a.pri?…}`. A bare name (`@shell32.dll,-1`) and a package
/// (`@{name?…}`) are not.
fn is_off_drive(indirect: &str) -> bool {
    let file = indirect.trim_start_matches(|c: char| c.is_whitespace() || "@{\"".contains(c));
    matches!(
        Path::new(file).components().next(),
        Some(Component::Prefix(p)) if !matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
    )
}

/// `@file.dll,-123` read from the file's string table (environment variables expanded); any
/// other value is the name itself. Empty when it can't be read, and for a file on another computer:
/// a folder's `desktop.ini` can name one, and listing the folder must not reach it.
pub fn resolve_indirect(value: &str) -> String {
    use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
    use windows::Win32::UI::Shell::SHLoadIndirectString;
    use windows::core::{HSTRING, PCWSTR};
    if !value.starts_with('@') {
        return value.to_owned();
    }
    let source = HSTRING::from(value);
    let mut expanded = vec![0u16; 1024];
    // SAFETY: source is NUL-terminated; the buffer and its length are passed together.
    let len = unsafe { ExpandEnvironmentStringsW(&source, Some(&mut expanded)) } as usize;
    let expanded = if len == 0 || len > expanded.len() {
        source.to_vec()
    } else {
        expanded[..len.saturating_sub(1)].to_vec()
    };
    if is_off_drive(&String::from_utf16_lossy(&expanded)) {
        return String::new();
    }
    let mut wide = expanded;
    wide.push(0);
    let mut out = vec![0u16; 512];
    // SAFETY: `wide` is NUL-terminated; the output buffer is ours.
    match unsafe { SHLoadIndirectString(PCWSTR(wide.as_ptr()), &mut out, None) } {
        Ok(()) => {
            let end = out.iter().position(|&c| c == 0).unwrap_or(out.len());
            String::from_utf16_lossy(&out[..end])
        }
        Err(_) => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name is never looked up on another computer, however the file is written; Windows' own
    /// libraries, those on a drive and packages are.
    #[test]
    fn no_name_comes_from_another_computer() {
        for value in [
            r"@\\far\x\a.dll,-1",
            r#"@ "\\far\x\a.dll",-1"#,
            "@//far/x/a.dll,-1",
            r"@\\?\UNC\far\x\a.dll,-1",
            r"@\\.\UNC\far\x\a.dll,-1",
            r"@{\\far\x\a.pri?ms-resource://a/b}",
        ] {
            assert!(is_off_drive(value), "{value}");
            assert_eq!(resolve_indirect(value), "", "{value}");
        }
        for value in [
            "@shell32.dll,-21770",
            r"@C:\Windows\System32\shell32.dll,-21770",
            r"@\\?\C:\Windows\System32\shell32.dll,-21770",
            "@{Microsoft.Windows.Photos_8wekyb3d8bbwe?ms-resource://Microsoft.Windows.Photos/a}",
        ] {
            assert!(!is_off_drive(value), "{value}");
        }
        assert!(!resolve_indirect("@%SystemRoot%\\system32\\shell32.dll,-21770").is_empty());
    }
}
