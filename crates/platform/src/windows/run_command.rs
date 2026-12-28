// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! The user's own commands (Settings › Context menu): a program or a script, started with the
//! arguments Arke made and in the folder shown.
//!
//! Windows starts it as it would from File Explorer, so a program that asks for administrator
//! rights, a shortcut, a name from "App Paths" and a script with a program of its own (`.py`,
//! `.ahk`, `.vbs`) all work. Three things are done here first:
//! - A name without a folder (`code`, `wt`) is looked up on `PATH`, with the endings of
//!   `PATHEXT`. Never in the folder shown: a file there that has the same name isn't what the
//!   command means.
//! - A batch script goes to `cmd` with every `%` kept as text, so a file called `100%sure%.txt`
//!   keeps its name.
//! - A PowerShell script is run, not opened in an editor.
//!
//! A command line longer than what takes it can read isn't started: `cmd` would only flash up and
//! close.
//!
//! A command typed in the path bar isn't taken from the folder shown either ([`typed`]).

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::error::PlatformError;

/// The endings tried for a name without one when `PATHEXT` isn't set.
const ENDINGS: &str = ".COM;.EXE;.BAT;.CMD";

/// The longest command line Windows starts a program with (`CreateProcessW`), in UTF-16 units with
/// the NUL that ends it.
const PROGRAM_LINE: usize = 32_767;
/// The longest line `cmd` reads.
const CMD_LINE: usize = 8_191;

/// What Windows is asked to start.
#[derive(Debug, PartialEq, Eq)]
struct Start {
    file: OsString,
    args: OsString,
    /// Whether it starts in the folder shown. Not for a name `PATH` doesn't have: Windows would
    /// look for it in that folder first.
    in_dir: bool,
    /// How long its command line may be.
    longest: usize,
}

impl Start {
    /// Whether the whole line, the program in quotes before its arguments, can be read.
    fn fits(&self) -> bool {
        use std::os::windows::ffi::OsStrExt as _;
        let units = |text: &OsStr| text.encode_wide().count();
        let around = "\"\" \0".len();
        units(&self.file) + units(&self.args) + around <= self.longest
    }
}

/// Starts `program` with `args` as its command line, as is, in `dir`. Returns once it has
/// started; [`std::io::ErrorKind::ArgumentListTooLong`] when that line is too long to. Background
/// thread.
pub fn run(program: &Path, args: &OsStr, dir: &Path) -> Result<(), PlatformError> {
    debug_assert!(!arke_core::fs::is_ui_thread());
    let found = crate::terminal::alias(program).or_else(|| find(program));
    let start = start(program, found, args, &system_dir());
    if !start.fits() {
        return Err(std::io::Error::from(std::io::ErrorKind::ArgumentListTooLong).into());
    }
    let dir = start.in_dir.then_some(dir);
    super::program_drop::start(&start.file, &start.args, dir, true)
}

/// `System32`, where Windows' own shells are and only Windows puts files: the folder to start in
/// what must not find a program in the folder shown.
pub fn system_dir() -> PathBuf {
    std::env::var_os("SystemRoot")
        .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
        .join("System32")
}

/// What `program`, typed in the folder `dir`, stands for. A name alone (`cmd`) is a program in
/// "App Paths" or on `PATH`, whatever `dir` holds: whoever made the folder may have put a `cmd.exe`
/// in it. Windows has them in that order too, so `code` is the editor, not the script on `PATH`.
/// Only a name neither has can be something in `dir`: a folder (a hidden one, say), or a file by
/// its whole name (`report.pdf`). `None` when it is none of these; a path is taken as it is.
/// Background thread.
pub fn typed(program: &Path, dir: &Path) -> Option<PathBuf> {
    if !is_name(program) {
        return Some(program.to_owned());
    }
    in_app_paths(program).or_else(|| find(program)).or_else(|| {
        let here = dir.join(program);
        if here.is_dir() {
            // With a separator at its end, `docs` can't be taken for a `docs.exe` beside it.
            return Some(here.join(""));
        }
        (program.extension().is_some() && here.is_file()).then_some(here)
    })
}

/// The program "App Paths" has for the name `program` (`excel`).
fn in_app_paths(program: &Path) -> Option<PathBuf> {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    let ending = if program.extension().is_some() {
        ""
    } else {
        ".exe"
    };
    let key = format!(
        r"Software\Microsoft\Windows\CurrentVersion\App Paths\{}{ending}",
        program.display()
    );
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .filter_map(|root| super::read_reg_string(root, &key, ""))
        .map(|file| PathBuf::from(super::shell_new::expand(file.trim().trim_matches('"'))))
        // An entry can outlive its program.
        .find(|file| file.is_absolute() && file.is_file())
}

/// Whether `program` is a name alone, to be looked up.
fn is_name(program: &Path) -> bool {
    let mut parts = program.components();
    matches!(parts.next(), Some(std::path::Component::Normal(_))) && parts.next().is_none()
}

/// The file `program`, a name alone, is on `PATH`.
fn find(program: &Path) -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let endings = std::env::var("PATHEXT").unwrap_or_else(|_| ENDINGS.to_owned());
    on_path(program, &path, &endings)
}

/// The file `program`, a name alone, is on `path`; `None` when it has a folder or isn't there.
fn on_path(program: &Path, path: &OsStr, endings: &str) -> Option<PathBuf> {
    if !is_name(program) {
        return None;
    }
    let mut names: Vec<OsString> = Vec::new();
    if program.extension().is_some() {
        names.push(program.as_os_str().to_owned());
    }
    for ending in endings.split(';').filter(|e| !e.is_empty()) {
        let mut name = program.as_os_str().to_owned();
        name.push(ending);
        names.push(name);
    }
    std::env::split_paths(path)
        // An entry like `.` would be a folder nobody chose.
        .filter(|folder| folder.is_absolute())
        .find_map(|folder| {
            names
                .iter()
                .map(|name| folder.join(name))
                .find(|file| file.is_file())
        })
}

/// How to start `program`, which is `found` on `PATH` if it was a name alone.
fn start(program: &Path, found: Option<PathBuf>, args: &OsStr, system: &Path) -> Start {
    let in_dir = found.is_some() || !is_name(program);
    let file = found.unwrap_or_else(|| program.to_owned());
    let ending = file
        .extension()
        .map_or_default(|e| e.to_string_lossy().to_ascii_lowercase());
    match ending.as_str() {
        "bat" | "cmd" => Start {
            args: batch_line(&file, args),
            file: system.join("cmd.exe").into_os_string(),
            in_dir,
            longest: CMD_LINE,
        },
        "ps1" => {
            let mut line = OsString::from("-ExecutionPolicy Bypass -File \"");
            line.push(&file);
            line.push("\"");
            push_args(&mut line, args);
            Start {
                file: system
                    .join(r"WindowsPowerShell\v1.0\powershell.exe")
                    .into_os_string(),
                args: line,
                in_dir,
                longest: PROGRAM_LINE,
            }
        }
        _ => Start {
            file: file.into_os_string(),
            args: args.to_owned(),
            in_dir,
            longest: PROGRAM_LINE,
        },
    }
}

fn push_args(line: &mut OsString, args: &OsStr) {
    if !args.is_empty() {
        line.push(" ");
        line.push(args);
    }
}

/// `cmd`'s command line for the batch script `file`: extensions on and delayed expansion off, so
/// that `%` is the only character that means something inside quotes, and each `%` written as one
/// that `cmd` turns back into itself (`%cd:~,%` is an empty text). The outer quotes are the ones
/// `/c` takes off.
fn batch_line(file: &Path, args: &OsStr) -> OsString {
    use std::os::windows::ffi::{OsStrExt as _, OsStringExt as _};
    let mut command = OsString::from("\"");
    command.push(file);
    command.push("\"");
    push_args(&mut command, args);
    let mut line: Vec<u16> = "/e:ON /v:OFF /d /c \"".encode_utf16().collect();
    for unit in command.encode_wide() {
        if unit == u16::from(b'%') {
            line.extend("%%cd:~,%".encode_utf16());
        } else {
            line.push(unit);
        }
    }
    line.push(u16::from(b'"'));
    OsString::from_wide(&line)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SYSTEM: &str = r"C:\Windows\System32";

    fn started(program: &str, found: Option<&str>, args: &str) -> Start {
        start(
            Path::new(program),
            found.map(PathBuf::from),
            OsStr::new(args),
            Path::new(SYSTEM),
        )
    }

    #[test]
    fn a_program_gets_its_arguments_as_they_are() {
        let start = started(r"C:\a b\x.exe", None, r#"-n "C:\100%\y.txt""#);
        assert_eq!(start.file, r"C:\a b\x.exe");
        assert_eq!(start.args, r#"-n "C:\100%\y.txt""#);
        assert!(start.in_dir);
    }

    #[test]
    fn a_batch_script_keeps_percent_signs() {
        let start = started(r"C:\s\go.CMD", None, r#""C:\100%os%.txt""#);
        assert_eq!(start.file, r"C:\Windows\System32\cmd.exe");
        assert_eq!(
            start.args,
            r#"/e:ON /v:OFF /d /c ""C:\s\go.CMD" "C:\100%%cd:~,%os%%cd:~,%.txt"""#
        );
    }

    /// As long as what takes the line can read and no longer: for a batch script that is `cmd`, with
    /// each `%` as long as it is written for it.
    #[test]
    fn a_line_too_long_for_what_reads_it_doesnt_start() {
        let fits = |program: &str, args: &str| started(program, None, args).fits();
        let around = r#""C:\x.exe" "#.len() + 1;
        assert!(fits(r"C:\x.exe", &"a".repeat(32_767 - around)));
        assert!(!fits(r"C:\x.exe", &"a".repeat(32_768 - around)));
        assert!(fits(r"C:\x.cmd", &"a".repeat(8_000)));
        assert!(!fits(r"C:\x.cmd", &"a".repeat(8_191)));
        assert!(!fits(r"C:\x.cmd", &"%".repeat(1_100)));
        let args = "a".repeat(8_191);
        let err = run(Path::new(r"C:\x.cmd"), OsStr::new(&args), Path::new(r"C:\"));
        assert!(matches!(
            err,
            Err(PlatformError::Io(err)) if err.kind() == std::io::ErrorKind::ArgumentListTooLong
        ));
    }

    #[test]
    fn a_powershell_script_is_run() {
        let start = started(r"C:\s\go.ps1", None, "");
        assert_eq!(
            start.file,
            r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe"
        );
        assert_eq!(start.args, r#"-ExecutionPolicy Bypass -File "C:\s\go.ps1""#);
    }

    /// `code` is `code.cmd` on `PATH`; a name `PATH` doesn't have never starts from the folder
    /// shown.
    #[test]
    fn a_name_is_looked_up_on_path_only() {
        let start = started("code", Some(r"C:\Code\bin\code.cmd"), "x");
        assert_eq!(start.file, r"C:\Windows\System32\cmd.exe");
        assert!(start.in_dir);
        let start = started("chrome", None, "x");
        assert_eq!(start.file, "chrome");
        assert!(!start.in_dir);

        let folder = std::env::temp_dir().join(format!("arke-run-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("tool.cmd"), "").unwrap();
        let path = std::env::join_paths([Path::new("."), folder.as_path()]).unwrap();
        let find = |name: &str| on_path(Path::new(name), &path, ".EXE;.CMD");
        assert_eq!(find("tool"), Some(folder.join("tool.CMD")));
        assert_eq!(find("tool.cmd"), Some(folder.join("tool.cmd")));
        assert_eq!(find("other"), None);
        assert_eq!(find(r"C:\x\tool"), None);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// A program typed in a folder is the one installed, not a file there with its name; a file
    /// there opens by its whole name, and a folder there still opens.
    #[test]
    fn a_typed_program_is_not_a_file_here_with_its_name() {
        let folder = tempfile::tempdir().unwrap();
        for name in ["cmd", "iexplore", "arke-none", "arke-docs"] {
            std::fs::write(folder.path().join(name).with_extension("exe"), "").unwrap();
        }
        std::fs::write(folder.path().join("arke-report.pdf"), "").unwrap();
        std::fs::create_dir(folder.path().join("arke-docs")).unwrap();
        let typed = |name: &str| typed(Path::new(name), folder.path());
        // Windows' own: the first is on `PATH`, the second only in "App Paths".
        for name in ["cmd", "cmd.exe", "iexplore", "iexplore.exe"] {
            let found = typed(name).expect(name);
            assert!(found.is_absolute(), "{}", found.display());
            assert!(!found.starts_with(folder.path()), "{}", found.display());
        }
        // "App Paths" comes first: this is the name as it is spelled there.
        assert!(typed("powershell").unwrap().ends_with("PowerShell.exe"));
        assert_eq!(typed("arke-none"), None);
        let report = folder.path().join("arke-report.pdf");
        assert_eq!(typed("arke-report.pdf"), Some(report));
        let docs = typed("arke-docs").unwrap();
        assert_eq!(docs, folder.path().join("arke-docs"));
        assert!(arke_core::path::ends_with_separator(&docs));
        let path = Path::new(r"C:\a b\x.exe");
        assert_eq!(typed(r"C:\a b\x.exe").as_deref(), Some(path));
    }
}
