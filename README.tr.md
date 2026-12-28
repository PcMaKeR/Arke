<p align="center"><img src="crates/app/assets/brand/arke.svg" width="96" alt="Arke logosu"></p>

<h1 align="center">Arke</h1>

<p align="center"><b>Windows için hiç donmayan bir dosya gezgini.</b><br>
GPU ile çizilir, Rust ile yazılmıştır, tek ve küçük bir exe.</p>

<p align="center"><a href="https://arke.page"><b>arke.page</b></a> · <a href="https://arke.page/docs">Kılavuzlar</a></p>

<p align="center">
  <a href="https://github.com/Koimsurai/Arke/releases"><img src="https://img.shields.io/github/v/release/Koimsurai/Arke?label=version&color=c2410c" alt="Son sürüm"></a>
  <a href="https://github.com/Koimsurai/Arke/stargazers"><img src="https://img.shields.io/github/stars/Koimsurai/Arke?style=flat&label=stars&color=c2410c" alt="GitHub yıldızları"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 ve 11">
  <a href="#linux-önizlemesi"><img src="https://img.shields.io/badge/Linux-beta-c2410c" alt="Linux beta"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0"></a>
</p>

<p align="center">
  <a href="https://trendshift.io/repositories/358399"><picture><source media="(prefers-color-scheme: dark)" srcset="https://trendshift.io/api/badge/trendshift/repositories/358399/daily?language=Rust&theme=dark"><img src="https://trendshift.io/api/badge/trendshift/repositories/358399/daily?language=Rust" width="250" height="55" alt="Trendshift: günün 1 numaralı Rust deposu"></picture></a>
  <a href="https://upstar.dev/r/Koimsurai/Arke"><picture><source media="(prefers-color-scheme: dark)" srcset="https://upstar.dev/badge/Koimsurai/Arke/award/windows-dark.svg"><img src="https://upstar.dev/badge/Koimsurai/Arke/award/windows.svg" width="250" height="55" alt="Upstar, Windows: haftanın 1 numaralı yükseleni"></picture></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="README.ko.md">한국어</a> · <b>Türkçe</b></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.webp">
  <img src=".github/assets/hero.webp" alt="Önizleme bölmesi ve bağlam menüsüyle bir klasör gösteren Arke">
</picture>

<div align="center">

### İndirme

| | x64 | ARM64 |
| --- | --- | --- |
| **Yükleyici** | [arke-setup.exe](https://github.com/Koimsurai/Arke/releases/latest/download/arke-setup.exe) | [arke-arm64-setup.exe](https://github.com/Koimsurai/Arke/releases/latest/download/arke-arm64-setup.exe) |
| **Taşınabilir** | [arke.exe](https://github.com/Koimsurai/Arke/releases/latest/download/arke.exe) | [arke-arm64.exe](https://github.com/Koimsurai/Arke/releases/latest/download/arke-arm64.exe) |

Hangisi olduğundan emin değil misiniz? Bilgisayarların çoğu x64'tür. Windows 10 sürüm 1809, Windows Server 2019 veya daha yenisi gerekir.

[Tüm sürümler](https://github.com/Koimsurai/Arke/releases) · [Scoop](#kurulum) · [Linux önizlemesi](#linux-önizlemesi)

</div>

> [!IMPORTANT]
> Arke yalnızca burada, [GitHub Releases](https://github.com/Koimsurai/Arke/releases) üzerinde ve [Scoop bucket](https://github.com/Koimsurai/scoop-bucket) aracılığıyla yayımlanır; [SourceForge](https://sourceforge.net/projects/arke/) üzerinde de bir yansısı vardır. Resmi web sitesi [arke.page](https://arke.page)'dir; indirme düğmeleri aynı GitHub sürümlerine gider. Diğer siteleri ben işletmiyorum ve onlardaki dosyalar resmi sürümlerle eşleşmiyor; `arke-explorer.com` ve `github.com/arke-file-explorer` [zararlı yazılım dağıtıyor](https://github.com/Koimsurai/Arke/issues/1034). Her sürümde karşılaştırabileceğiniz SHA-256 sağlama toplamları listelenir ve Arke ilk açılışında asla yönetici hakkı istemez.

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>22 sn</h3>20.000 küçük dosyayı kopyalamak için<br><sub>Dosya Gezgini: 3½ dk</sub></td>
    <td align="center" width="25%"><h3>0,2 sn</h3>20.000 dosyalık bir klasörü Geri Dönüşüm Kutusu'na göndermek için<br><sub>Dosya Gezgini: 22 sn</sub></td>
    <td align="center" width="25%"><h3>3 sn</h3>C: üzerinde herhangi bir yerdeki dosyayı bulmak için<br><sub>Dosya Gezgini: 90 sn sonunda hiçbir şey yok</sub></td>
    <td align="center" width="25%"><h3>0</h3>telemetri, hesap<br>veya reklam<br><sub>ücretsiz ve açık kaynak</sub></td>
  </tr>
</table>

## Neden Arke

- **Yanıt vermeyi sürdürür.** Listeleme, sıralama, küçük resimler, arama ve dosya işlemlerinin tümü
  arayüz iş parçacığının dışında çalışır. Çevrimdışı bir ağ paylaşımı veya 100.000 dosyalık bir klasör
  kaydırmanıza, yazmanıza ya da sekme değiştirmenize engel olmaz.
- **Dosyalarda da hızlıdır.** Kopyalamalar birkaç dosyayı aynı anda işler ve koca bir klasör, içinde
  kaç dosya olursa olsun tek adımda Geri Dönüşüm Kutusu'na gider.
- **Her şeyi anında bulur.** Arke yerel sürücülerinizin dosya adı dizinini tutar; dizin, açtığınız anda
  günceldir.
- **Aynı anda birçok klasörle çalışmak için yapılmıştır.** Dikey bir kenar çubuğunda sekmeler, bir tık
  uzakta çalışma alanları ve yan yana iki klasör.
- **Sisteminize zarar vermez.** Siz istemedikçe Windows'ta hiçbir şey değişmez ([neyin
  değişebileceği ve nasıl geri alınacağı](docs/system-changes.md), İngilizce). Diğer programların kabuk
  uzantıları ayrı bir işlemde çalışır; bu yüzden hatalı bir uzantı Arke'yi çökertemez.

Arke işinize yarıyorsa GitHub'da vereceğiniz bir ⭐ başkalarının onu bulmasına yardımcı olur.

## Özellikler

<table>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/layout-editor-dark.webp"><img src=".github/assets/layout-editor.webp" alt="Sil düğmesi araç çubuğundan düzen düzenleyicisinin kutusuna sürükleniyor"></picture><br><b>Düzen düzenleyicisi</b><br>Araç çubuğunun düğmelerini ve kenar çubuğunun bölümlerini doğrudan pencerede sürükleyin, kullanmadıklarınızı gizleyin.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/photos-dark.webp"><img src=".github/assets/photos.webp" alt="Yanında aylar ve yıllarla Fotoğraflar görünümünde kaydırma"></picture><br><b>Fotoğraflar görünümü</b><br>Resimler kendi oranlarında, hiçbiri kırpılmadan, yanlarında aylar ve yıllarla.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/split-view-dark.webp"><img src=".github/assets/split-view.webp" alt="Yan yana iki klasör; solda ayrıntılar, sağda simgeler"></picture><br><b>Bölünmüş görünüm</b><br>Eşzamanlı gezilen ya da karşılaştırılan, yan yana iki klasör. Sekmeler üstteyken her tarafın kendi sekmeleri olur.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/quick-look-dark.webp"><img src=".github/assets/quick-look.webp" alt="Bir Markdown dosyasını gösteren Hızlı Bakış"></picture><br><b>Hızlı Bakış</b><br>Boşluk tuşu resimleri, kamera ham dosyalarını, PDF, Office, Markdown, kod, arşiv, video ve ses dosyalarını önizler.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/tags-dark.webp"><img src=".github/assets/tags.webp" alt="Bir etiketin üzerine gelindiğinde onu taşıyan dosyalar öne çıkıyor"></picture><br><b>Etiketler</b><br>Bir dosya veya klasöre sürükleyerek ya da menüden dilediğiniz sayıda etiket ekleyin. Nelerde olduğunu görmek için bir etiketin üzerine gelin veya etiketi arayın.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/search-dark.webp"><img src=".github/assets/search.webp" alt="Bir ad yazarken tüm bilgisayardan gelen sonuçlar"></picture><br><b>Arama</b><br>Yazdıkça, bir klasörde ya da tüm bilgisayarda; tür, boyut ve tarih filtreleriyle ve dosyaların içinde (<a href="docs/search.md">arama sözdizimi</a>, İngilizce).</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/shelf-dark.webp"><img src=".github/assets/shelf.webp" alt="Raftaki iki dosyayı açık klasöre kopyalama"></picture><br><b>Raf</b><br>Farklı klasörlerden dosya toplayın, sonra hepsini ait oldukları yere bırakın.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/workspaces-dark.webp"><img src=".github/assets/workspaces.webp" alt="Kenar çubuğunun altında çalışma alanları arasında geçiş"></picture><br><b>Çalışma alanları</b><br>Tek simge olarak saklanan bir sekme kümesi. Başka bir kümeye geçmek için tıklayın.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/context-menu-dark.webp"><img src=".github/assets/context-menu.webp" alt="Arke'nin bağlam menüsü"></picture><br><b>Hızlı bir bağlam menüsü</b><br>Öğeler sizin sıranızla, kendi program ve betikleriniz de içinde. Tam Windows menüsü bir tık uzakta.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/themes-dark.webp"><img src=".github/assets/themes.webp" alt="Açık ve koyu tema ile vurgu rengi ayarları"></picture><br><b>Sizin renkleriniz</b><br>Açık, koyu, koyu gri ve siyah temalar, vurgu renkleri ve arka plan tonu veya resmi.</td>
  </tr>
</table>

- **Kenar çubuğu**: gruplar halinde Sık Kullanılanlar ve sekmeleriniz; sekmeler orada ya da üstte.
- **Görünümler**: Ayrıntılar, Liste, simgeler, sütunlar ve Fotoğraflar. Her klasör görünümünü,
  sıralamasını, gruplandırmasını ve sütunlarını anımsar.
- **Dosyalar**: tek tek duraklatabileceğiniz işler, geri alma ve yineleme ile toplu yeniden adlandırma.
- **Yerler**: çevrimdışıyken hemen hata veren ve birçok küçük dosyayı aynı anda alan ağ paylaşımları,
  OneDrive durumu, telefonlar, SFTP, WebDAV ve FTP (deneysel) ile zip, 7z, tar ve RAR arşivleri.
- **Windows**: isterseniz klasörleri Dosya Gezgini yerine açar; betikler ve başlatıcılar onunla
  konuşabilir ([tümleştirme](docs/integration.md), İngilizce).
- **Klavye ve ekran okuyucular**: her şeye klavyeden erişilebilir, her kısayol değiştirilebilir
  ([klavye kılavuzu](docs/keyboard.md), İngilizce) ve ekran okuyucularla çalışır (NVDA ile denendi).

[Tüm özellikler](docs/features.md) · [Sorular ve bilinen sınırlamalar](docs/faq.md) · [Tüm belgeler](docs/README.md) (İngilizce) · [Değişiklik günlüğü](CHANGELOG.md)

## Performans

<p align="center"><img src=".github/assets/responsive.gif" alt="Arke 100.000 dosyalık bir klasörde: dosyalar listelenirken kaydırma, sıralamayı ters çevirme ve aramayı açma, ardından gezinme sürerken çevrimdışı bir sunucuyu bildirme (gerçek zamanlı)"></p>

Aynı bilgisayarda ve aynı dosyalarla yan yana; her biri tuşa basıldığı andan itibaren ölçüldü
(sayaçlar gerçek saniyeleri gösterir):

<p align="center"><img src=".github/assets/copy-compare.gif" alt="20.011 dosyalık (154 MB) bir klasörü başka bir klasöre kopyalama: Arke 22,2 sn, Dosya Gezgini 208,1 sn (8× hız; sayaçlar gerçek saniyeleri gösterir)"><br><sub>20.011 dosyayı (154 MB) başka bir klasöre kopyalama · 8× hız</sub></p>

<p align="center"><img src=".github/assets/delete-compare.gif" alt="20.011 dosyalık bir klasörü Geri Dönüşüm Kutusu'na gönderme: Arke 0,2 sn, Dosya Gezgini 22,0 sn (2× hız; sayaçlar gerçek saniyeleri gösterir)"><br><sub>O klasörü Geri Dönüşüm Kutusu'na gönderme · 2× hız</sub></p>

<p align="center"><img src=".github/assets/search-compare.gif" alt="Windows Search'ün dizine aldığı klasörlerin dışında, tüm C: üzerinde mintty.exe arama: Arke 3,4 sn içinde bulur, Dosya Gezgini 90 sn sonunda sonuç vermez (6× hız; sayaçlar gerçek saniyeleri gösterir)"><br><sub>C: üzerinde herhangi bir yerdeki tek bir dosyayı bulma · 6× hız</sub></p>

| | Arke 0.14 | Karşılaştırma için |
| --- | --- | --- |
| 20.011 dosyayı (154 MB) başka bir klasöre kopyalama | 22,2 sn | Dosya Gezgini: 208,1 sn |
| 20.011 dosyalık bir klasörü Geri Dönüşüm Kutusu'na gönderme | 0,2 sn | Dosya Gezgini: 22,0 sn |
| 20.011 dosyalık bir klasörü kalıcı olarak silme (Shift+Delete) | 9,1 sn | Dosya Gezgini: 35,3 sn |
| 20.000 dosyayı aynı sürücüdeki başka bir klasöre taşıma | 33,6 sn | Dosya Gezgini: 82,1 sn |
| Bir ZIP dosyasından 10.019 dosya çıkartma | 7,7 sn | Dosya Gezgini: 120,2 sn |
| 2.050 küçük dosyayı bir ağ paylaşımına kopyalama‡ | 21,8 sn | Dosya Gezgini: 85,5 sn |
| 1 GB'lık bir metin günlüğünü bir ağ paylaşımına kopyalama‡ | 15,8 sn | Dosya Gezgini: 46,0 sn |
| C: üzerinde herhangi bir yerdeki bir dosyayı bulma\* | 3,4 sn | Dosya Gezgini: 90 sn sonunda sonuç yok |
| 1.000.000 dosyalık bir klasörü açma† | 2,5 sn, 319 MB | File Pilot 0.8.5: 3,1 sn, 667 MB · Dosya Gezgini: 5,7 sn |
| Bir ReFS sürücüsünü (1,3 milyon öğe) sıfırdan dizine alma | 10,2 sn | Everything 1.4.1: 118 sn |

Tümü, her programı yavaşlatan, şirket yönetimli bir virüsten koruma yazılımı olan tek bir bilgisayarda
ölçüldü. Yalnızca Microsoft Defender varken farklar daha küçüktür:
[başka bir bilgisayardan değerler](docs/benchmarks.md#with-microsoft-defender-alone) (İngilizce).<br>
\* Windows Search'ün dizine aldığı klasörlerin dışında; bunların içinde Dosya Gezgini çok daha
hızlıdır.<br>
† Virüsten koruma denetlerken Arke'nin penceresinin her açılışta görünmesi 2 ila 4 sn sürdü.
Pencerenin görünmesinden tam listeye kadar: Arke 0,3 sn, File Pilot 2,7 sn, Dosya Gezgini 5,3 sn.<br>
‡ Wi-Fi üzerinden bir dizüstü bilgisayardaki Windows paylaşımı (yaklaşık 20 MB/sn). Arke birkaç
dosyayı aynı anda kopyalar ve en çok metne yarayan SMB sıkıştırmasını ister; zaten sıkıştırılmış
dosyaların kazancı daha azdır.<br>
[Nasıl ölçüldü](docs/benchmarks.md) (İngilizce)

## Kurulum

İki indirme de aynı Arke'dir; özellikleri ve güncellemeleri aynıdır:

- **Yükleyici**: Arke'yi Başlat menüsüne ve Ayarlar › Uygulamalar'a ekler; yönetici onayı olmadan
  yalnızca sizin hesabınız için ya da tüm kullanıcılar için.
- **Taşınabilir**: herhangi bir klasörden çalışan tek bir exe. Ayarlar › Hakkında ve güncelleştirmeler ›
  **Arke'yi bu bilgisayardan kaldır** onu kaldırır.

[Scoop](https://scoop.sh) ile; Scoop sonrasında onu güncel de tutar:

```bash
scoop bucket add arke https://github.com/Koimsurai/scoop-bucket
scoop install arke/arke
```

Arke yaklaşık saatte bir GitHub'da yeni sürüm olup olmadığını denetler ve yalnızca kendi anahtarıyla
imzalanmış dosyaları yükler. Exe dosyaları Windows için kod imzalı değildir; bu yüzden SmartScreen ilk
seferde onay isteyebilir ([adım adım](https://arke.page/docs), İngilizce).

### Linux önizlemesi

Arke, şimdilik sürüm adaylarıyla birlikte gelen bir önizleme olarak Linux'ta da çalışır: X11 ve
Wayland, x86_64 ve ARM64. Şu komut onu root olmadan giriş klasörünüze kurar:

```bash
curl -fsSL https://github.com/Koimsurai/Arke/releases/latest/download/install.sh | sh
```

[Paketler, dağıtımlar ve şimdiye kadar çalışanlar](https://github.com/Koimsurai/Arke/issues/65)
(İngilizce)

## SSS

<details>
<summary><b>Evde veya işte yalnızca kullanırsam AGPL beni etkiler mi?</b></summary>

Hayır. Lisans yalnızca değiştirilmiş bir Arke'yi dağıttığınızda (veya ağ üzerinden sunduğunuzda)
yükümlülük getirir; bir şirket içinde olsa bile kullanmak hiçbir yükümlülük getirmez.

</details>

<details>
<summary><b>Sistemimde neyi değiştirir ve nasıl kaldırırım?</b></summary>

Siz istemedikçe hiçbir şeyi. Yükleyici, isteğe bağlı arama hizmeti ve isteğe bağlı "Klasörleri Arke'de
aç" ayarı kayıt defterine yazar; her biri, kaldırdığınızda veya kapattığınızda geri alınır.
[Arke sisteminizde neyi değiştirir](docs/system-changes.md) (İngilizce) her anahtarı ve dosyayı
listeler. Ayarlar › Hakkında ve güncelleştirmeler › **Arke'yi bu bilgisayardan kaldır** hepsini
kaldırır.

</details>

<details>
<summary><b>SmartScreen veya virüsten koruma programım neden uyarıyor?</b></summary>

Exe dosyaları kod imzalı değildir ve imzasız yeni bir exe'nin SmartScreen'de itibarı yoktur. Her sürüm
SHA-256 sağlama toplamları ve bir VirusTotal taramasıyla gelir, `gh attestation verify
arke-<version>.exe -R Koimsurai/Arke` bir exe'nin bu deponun sürüm iş akışıyla derlendiğini doğrular ve
isterseniz kaynaktan kendiniz de derleyebilirsiniz.

Bazı virüsten koruma yazılımları, siz izin verene kadar her yeni sürümü engeller. Güncellemeden sonra
yeni sürümü durdurursa Arke önceki sürümünüzü geri koyar ve bunu bildirir; `arke.exe` dosyasına izin
verip yeniden güncelleyin.

</details>

<details>
<summary><b>Linux veya macOS sürümü olacak mı?</b></summary>

Linux [önizlemede](#linux-önizlemesi). macOS daha sonra gelecek: ilk araştırma turu Arke'nin orada
çalışabileceğini gösteriyor, ancak henüz bir tarih yok
([güncel durum](https://github.com/Koimsurai/Arke/discussions/1314)).

</details>

## Arke'nin yapmayacakları

Bunlar sık gündeme gelir ve karara bağlanmıştır;
[nedenleri ve yerine ne kullanılacağı](docs/what-arke-wont-do.md) (İngilizce).

- **Arke'nin içinde çalışan eklentiler.** Diğer programlar onunla
  [tümleştirme API'si](docs/integration.md) üzerinden çalışır.
- **Varsayılan olarak başka programlara kod sokmak.** Onların Aç ve Kaydet iletişim kutularını
  değiştirmek bunu gerektirirdi; [güncel durum](https://github.com/Koimsurai/Arke/discussions/1288).
- **Kendiliğinden yönetici olarak çalışmak.** Yalnızca buna gerek duyan işlem sorar.
- **Tek bir programa özel destek.**
- Arke'ninki yerine **Windows'un kendi bağlam menüsü**. Diğer programların öğeleri Arke'nin menüsünde
  de vardır; isterseniz hepsi ilk düzeyde.
- **İstemediğiniz ağ erişimi** veya telemetri.
- Arke'nin içinde bir **web tarayıcısı**.
- **Her tercih için bir ayar** veya **Arke'yi yavaşlatan herhangi bir şey**.
- Yaklaşık 1.0'a kadar **pull request**.

## Geri bildirim

**Ayarlar › Hakkında ve güncelleştirmeler › Sorun bildirin veya fikir önerin**, sürümlerinizi, başlıca
ayarları ve son günlük satırlarını içeren bir konu (issue) doldurur; hesap, bilgisayar, sunucu ve dosya
adlarınız çıkarılır. Windows'ta ayrıca Arke'nin nasıl kurulu olduğunu (klasör adları gizli) ve bellek
kullanımını, Windows Güvenliği'nin listelediği virüsten koruma ürünlerini ve açık olup olmadıklarını,
virüsten koruma dosya sistemi filtrelerini ve her sürücünün türünü, dosya sistemini, Dev Drive
durumunu, BitLocker kilidini ve boş alanını (etiketler gizli) belirtir. Herhangi bir şey gönderilmeden
önce metnin tam halini görürsünüz. Arke başlamazsa günlük `%LOCALAPPDATA%\Arke\arke.log` dosyasındadır
(Linux'ta `~/.local/state/arke/arke.log`). Fikirler ve ifade düzeltmeleri de
[issues](https://github.com/Koimsurai/Arke/issues) üzerinden memnuniyetle karşılanır.

## Arke'yi desteklemek

Arke ücretsiz ve açık kaynaktır, ücretli sürümü yoktur ve her özellik herkese açıktır. Teşekkür etmek
isterseniz [Ko-fi](https://ko-fi.com/koimsurai) üzerinden ya da WeChat Pay veya Alipay ile
[爱发电 (Afdian)](https://afdian.com/a/koimsurai) üzerinden edebilirsiniz.
Para yalnızca Arke'nin geliştirilmesinde kullanılan yapay zekâ araçlarına ve test makinelerine gider.
Hiçbir şeyin kilidini açmaz; desteklememek de tamamen sorun değildir.

## Kaynaktan derleme

Windows 10 veya 11, MSVC derleme araçları ve rustup gerekir.

```bash
cargo arke                     # run
cargo nextest run --workspace  # tests
```

Kurallar ve sürüm süreci [CONTRIBUTING.md](CONTRIBUTING.md) dosyasında, kodun yapısı
[docs/architecture.md](docs/architecture.md) dosyasındadır (ikisi de İngilizce).

## Kod imzalama ilkesi

Arke, kod imzalama için SignPath Foundation'a başvuruyor. Sürümler henüz imzalı değil.

Onaylandığında: free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by
[SignPath Foundation](https://signpath.org/) (ücretsiz kod imzalama SignPath.io tarafından sağlanır,
sertifika SignPath Foundation tarafından verilir).

- Commit ve inceleme yetkilisi: [Koimsurai](https://github.com/Koimsurai)
- Onay yetkilisi: [Koimsurai](https://github.com/Koimsurai)

Yalnızca bu deponun sürüm iş akışının GitHub Actions üzerinde etiketli bir commit'ten derlediği exe
dosyaları imzalanacak ve her sürümü imzalanmadan önce elle onaylayacağım.

## Gizlilik

Arke siz veya dosyalarınız hakkında hiçbir veri toplamaz ve göndermez. Yalnızca GitHub'da yeni sürüm
denetlemek (kapatılabilir), sürüm indirmek ve sizin açtığınız ağ konumlarına ulaşmak için çevrimiçi olur
([ayrıntılar](docs/system-changes.md#network-access), İngilizce).

## Teşekkürler

Arke, Zed düzenleyicisinin arayüz çatısı olan
[GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) üzerine kuruludur. Arama sözdizimi
[Everything](https://www.voidtools.com/) örneğini izler, görünüm [Files](https://files.community/)
uygulamasına çok şey borçludur, sekme kenar çubuğu da Arc tarayıcısına bir selamdır.
[LINUX DO](https://linux.do) topluluğuna teşekkürler.

Arke, [Windows Weekly 1013](https://twit.tv/shows/windows-weekly/episodes/1013) programının uygulama
seçimi oldu ve [Thurrott](https://www.thurrott.com/windows/windows-11/344630/tip-get-this-free-rust-based-file-explorer-replacement),
[Neowin](https://www.neowin.net/news/all-new-windows-11-file-explorer-shows-insane-speed-feats-vs-official-microsoft-app/),
[Wccftech](https://wccftech.com/this-free-rust-based-windows-11-file-explorer-alternative-sends-20000-files-to-the-recycle-bin-in-just-0-2-seconds-over-200x-faster-than-microsofts-own/),
[Mado no Mori](https://forest.watch.impress.co.jp/docs/review/2163895.html) (Japonca),
[WinFuture](https://winfuture.de/news,163197.html) (Almanca),
[IT-Connect](https://www.it-connect.fr/arke-alternative-explorateur-fichiers-windows/) (Fransızca) ve
[Ruan Yifeng'in haftalık teknoloji yazısı #420](https://www.ruanyifeng.com/blog/2026/11/weekly-issue-420.html)
(Çince) tarafından haber yapıldı.
[awesome-rust](https://github.com/rust-unofficial/awesome-rust),
[awesome-gpui](https://github.com/zed-industries/awesome-gpui) ve
[AlternativeTo](https://alternativeto.net/software/arke/about/) listelerinde yer alır.

## Adı

Arke (AR-ki), Yunan mitolojisinde gökkuşağı tanrıçası ve tanrıların habercisi İris'in ikiz kardeşidir.
Önce adını İris koymak istemiştim: hızlı, güzel ve sürekli bir şeyleri bir yerden başka bir yere
taşıyor. Ama İris'i zaten herkes biliyor. Arke'nin de ışıldayan kanatları vardı; ta ki Titanların
tarafını tutup Zeus kanatlarını alana kadar. Kimileri onun, kardeşininkinin yanındaki ikinci, daha
soluk gökkuşağı olduğunu söyler; bir dahaki çifte gökkuşağında onu arayın. Ad aynı zamanda Arc
tarayıcısına bir selamdır.

## Yıldız geçmişi

<a href="https://www.star-history.com/#Koimsurai/Arke&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Koimsurai/Arke&type=Date&theme=dark">
    <img src="https://api.star-history.com/svg?repos=Koimsurai/Arke&type=Date" alt="Arke'nin zaman içindeki GitHub yıldızları">
  </picture>
</a>

## Lisans

[AGPL-3.0](LICENSE). Üçüncü taraf bildirimleri [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md),
bağımlılıkların lisans metinleri [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) dosyasındadır.

Arke'yi fork edip değiştirebilirsiniz. Değiştirilmiş bir sürüm yayımlarsanız telif hakkı bildirimini
koruyun, değiştirildiğini belirtin ve ona kendi adını ve logosunu verin: bkz. [NOTICE](NOTICE) ve
[TRADEMARK.md](TRADEMARK.md).

Copyright © 2026 Koimsurai ([NOTICE](NOTICE))
