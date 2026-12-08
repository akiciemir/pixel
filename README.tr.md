<a id="readme-top"></a>

[![Contributors][contributors-shield]][contributors-url]
[![Forks][forks-shield]][forks-url]
[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![License][license-shield]][license-url]

<br />
<div align="center">
  <a href="https://github.com/akiciemir/pixel">
    <img src="assets/logo.svg" alt="Logo" width="80" height="80">
  </a>

  <h3 align="center">Pixel</h3>

  <p align="center">
    Windows için ekran renk seçici. Canlı büyüteç, paletler, renk uyumları, tonlar, WCAG kontrastı.
    <br />
    <a href="#usage"><strong>Belgelere göz at »</strong></a>
    <br />
    <br />
    <a href="https://github.com/akiciemir/pixel/releases/latest">İndir</a>
    &middot;
    <a href="https://github.com/akiciemir/pixel/issues/new?labels=bug">Hata Bildir</a>
    &middot;
    <a href="https://github.com/akiciemir/pixel/issues/new?labels=enhancement">Özellik İste</a>
    <br />
    <a href="README.md">English</a> | Türkçe
  </p>
</div>

<details>
  <summary>İçindekiler</summary>
  <ol>
    <li><a href="#about-the-project">Proje Hakkında</a><ul><li><a href="#built-with">Kullanılan Teknolojiler</a></li></ul></li>
    <li><a href="#getting-started">Başlarken</a><ul><li><a href="#prerequisites">Gereksinimler</a></li><li><a href="#installation">Kurulum</a></li></ul></li>
    <li><a href="#usage">Kullanım</a></li>
    <li><a href="#roadmap">Yol Haritası</a></li>
    <li><a href="#contributing">Katkı</a></li>
    <li><a href="#license">Lisans</a></li>
    <li><a href="#contact">İletişim</a></li>
    <li><a href="#acknowledgments">Teşekkürler</a></li>
  </ol>
</details>

<a id="about-the-project"></a>

## Proje Hakkında

### Özellikler

- Global kısayolla (varsayılan `Win+Shift+C`) ekrandaki herhangi bir pikseli seçme.
- İmlecin yanında canlı büyüteç. Ok tuşları imleci bir piksel, `Shift` + ok on piksel kaydırır.
- Tek tıkla kopyalanan HEX, RGB ve HSL değerleri. Seçilen renk otomatik kopyalanır.
- Son 30 seçilen rengin geçmişi.
- Adlandırılmış paletler: oluşturma, yeniden adlandırma, silme, renk ekleme ve çıkarma.
- Paleti CSS değişkenleri, HEX listesi veya JSON olarak dışa aktarma.
- RGB/HSL veya RYB (ressam) çarkında renk uyumu grupları. Temel tonu döndürmek için çarkı sürükleyin.
- Geçerli renk için 50–900 ton skalası.
- Normal ve büyük metin için AA ve AAA sonuçlarıyla WCAG 2.x kontrast denetimi.
- Pencere boyutu, renkler, opaklık, always-on-top, saydamlık ve arka plan fotoğrafı için JSON config.
- Gizli başlangıç ve Windows autostart. Başlat menüsünden, Windows Arama'dan veya [zest](https://github.com/akiciemir/zest) gibi bir başlatıcıdan açılır.
- Tauri yok, webview yok.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="built-with"></a>

### Kullanılan Teknolojiler

* [![Rust][Rust-badge]][Rust-url]
* [![egui][egui-badge]][egui-url]

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="getting-started"></a>

## Başlarken

<a id="prerequisites"></a>

### Gereksinimler

- Windows 10 sürüm 2004 veya üstü ya da Windows 11.
- Rust stable, yalnızca kaynaktan derlerken.

<a id="installation"></a>

### Kurulum

Son sürümü indirir, autostart kaydeder ve Pixel'i başlatır:

```powershell
irm https://raw.githubusercontent.com/akiciemir/pixel/main/install.ps1 | iex
```

Veya klonlanmış depodan derle:

```powershell
.\install.ps1 -FromSource
```

Script önce çalışan Pixel'i durdurur, `pixel.exe` dosyasını `%LOCALAPPDATA%\pixel` altına kopyalar, Başlat menüsü kısayolunu ve autostart kaydını ekler, Pixel'i arka planda başlatır. Eski `%USERPROFILE%\.pixel` ve `%LOCALAPPDATA%\pixel` klasörlerindeki config, geçmiş ve paletler `%USERPROFILE%\.config\aea\.pixel` altına taşınır. Seçenekler: `-InstallDir <yol>`, özel depo için `-Token <github token>` (veya `GH_TOKEN`).

#### Kaldırma

```powershell
.\uninstall.ps1
```

Pixel'i durdurur, autostart kaydını ve Başlat menüsü kısayolunu siler, `%LOCALAPPDATA%\pixel` ve `%USERPROFILE%\.config\aea\.pixel` klasörlerini siler. `%USERPROFILE%\.config\aea\.pixel` (geçmiş, paletler ve config) kalsın istersen `-KeepData` ekle.

#### Derleme ve çalıştırma

```powershell
cargo build --release
.\target\release\pixel.exe
```

Elle başlatılınca Pixel penceresini gösterir. `--background` ile başlatılınca (autostart böyle başlatır) gizli kalır. Aynı anda tek Pixel çalışır: örneğin Windows Arama'dan yeniden başlatmak çalışan Pixel'i gösterir.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="usage"></a>

## Kullanım

### Renk uyumu kuralları

| Kural | Çarktaki tonlar | Kullanım |
|---|---|---|
| Karşıt (complementary) | temel, +180° | En güçlü kontrast. Renklerden birini vurgu olarak kullanın. |
| Komşu (analogous) | temel, ±aralık (varsayılan 30°) | Sakin ve bütünlüklü. Bir renk baskın olsun. |
| Üçlü (triadic) | temel, +120°, +240° | Canlı ama dengeli. |
| Ayrık karşıt (split complementary) | temel, 180° ± aralık | Karşıttan daha az gerilimli kontrast. |
| Dörtlü (tetradic, dikdörtgen) | temel, +60°, +180°, +240° | İki karşıt çift. Bir ton öne çıksın. |
| Kare (square) | temel, +90°, +180°, +270° | Eşit aralıklı dört ton. Bir baskın tonla en iyi sonucu verir. |
| Tek renk (monochromatic) | aynı ton, beş açıklık adımı | Güvenli ve zarif. |

RGB/HSL çarkı CSS ve tasarım araçlarındaki ton değerleriyle örtüşür: kırmızının karşıtı camgöbeğidir. RYB çarkı geleneksel ressam çarkını izler: kırmızının karşıtı yeşil, sarınınki mor, mavininki turuncudur. Tek renk dışındaki tüm kurallar temel rengin doygunluğunu ve açıklığını korur.

### Renk seçme

| Girdi | İşlem |
|---|---|
| Kısayol | Seçimi başlatır, seçim sürüyorsa iptal eder |
| Sol tık, `Enter`, `Space` | İmlecin altındaki pikseli seçer |
| Ok tuşları | İmleci 1 px kaydırır (`Shift`: 10 px) |
| Sağ tık, `Esc` | İptal |

Seçim sırasında tıklamalar ve bu tuşlar diğer programlara ulaşmaz. Seçimden sonra ana pencere yeni renkle açılır.

Ana pencerede `Esc` veya kapatma düğmesi pencereyi gizler. Pixel kısayol için çalışmaya devam eder. Tamamen kapatmak için **Quit** düğmesini kullanın.

### Config

İlk açılışta oluşturulan config dosyası:

```text
%USERPROFILE%\.config\aea\.pixel\config.json
```

Dosya yoksa veya geçersizse Pixel varsayılanları kullanır ve çökmez. Tek bir geçersiz değer yalnızca kendi varsayılanına döner; diğer değerler korunur.

```json
{
  "shortcut": "Win+Shift+C",
  "copy_format": "hex",
  "width": 880,
  "height": 640,
  "always_on_top": false,
  "transparent": false,
  "opacity": 1.0,
  "background_color": "#16161a",
  "surface_color": "#1f1f25",
  "accent_color": "#3b82f6",
  "text_color": null,
  "background_image": "C:\\Users\\A\\Pictures\\bg.png",
  "background_image_fit": "fill"
}
```

`shortcut`, `Win`, `Ctrl`, `Alt`, `Shift` değiştiricileri ve bir tuş alır, örneğin `Ctrl+Alt+P`. Değiştiricisiz tuş yalnızca `F1`–`F24` için kabul edilir. Geçersiz kısayollar `Win+Shift+C` olur. Kısayol başka bir programa aitse Pixel harfler, rakamlar ve `F1`–`F24` için onu klavye kancasıyla yine yakalar.

`copy_format`, seçimden sonra kopyalanan biçimi belirler: `hex`, `rgb` veya `hsl`.

`width` ve `height` açılıştaki pencere boyutunu belirler, en az `720` × `540`.

`background_color` pencereyi, `surface_color` üst çubuğu doldurur, `accent_color` seçim düğmesini ve seçili öğeleri renklendirir. `text_color` yazı rengini değiştirir; `null` temanın varsayılanını korur. Renkler `#rgb`, `#rgba`, `#rrggbb` veya `#rrggbbaa` kabul eder. Alfa değeri `ff` altında olan bir renk masaüstünü arkadan gösterir.

`opacity`, `0.0` ile `1.0` arasına sınırlanır ve arka plan rengine, üst çubuğa ve arka plan fotoğrafına uygulanır. Renk örnekleri ve yazılar tam opak kalır, böylece karşılaştırdığın renkler doğru görünür. `transparent: true` arka plan ve üst çubuk dolgusunu tamamen kaldırır. Menüler ve ipuçları her zaman opak kalır.

`background_image` yerel PNG veya JPG dosyası alır; eksik veya geçersiz fotoğraflar atlanır ve log'a yazılır. `background_image_fit`, `stretch`, `fit`, `fill` veya `center` alır.

Config'i düzenledikten sonra Pixel'i yeniden başlatın.

### Veri

```text
%USERPROFILE%\.config\aea\.pixel\state.json
%USERPROFILE%\.config\aea\.pixel\pixel.log
```

`state.json` geçerli rengi, geçmişi, paletleri ve seçili çarkı tutar. `pixel.log` kısayol, kanca, arka plan fotoğrafı ve kaydetme hatalarını oluştuklarında tutar.

### Autostart

Kurulum Pixel'i şuraya kaydeder:

```text
HKCU\Software\Microsoft\Windows\CurrentVersion\Run
```

Değer adı: `pixel`, komut `"<yol>\pixel.exe" --background`. Yönetici yetkisi gerekmez.

### Testler

```powershell
cargo test
```

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="roadmap"></a>

## Yol Haritası

- [x] Canlı büyüteç ve HEX, RGB, HSL değerleri
- [x] CSS, HEX ve JSON dışa aktarmalı adlandırılmış paletler
- [x] Renk uyumları, ton skalası ve WCAG kontrast denetimi
- [ ] .exe ve pencereye gömülü ikon

Önerilen özelliklerin (ve bilinen sorunların) tam listesi için [açık issue'lara](https://github.com/akiciemir/pixel/issues) bakın.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="contributing"></a>

## Katkı

Katkılarınızı bekliyoruz. Önce [CONTRIBUTING.md](CONTRIBUTING.md) dosyasını (İngilizce) okuyun, sonra:

1. Projeyi fork edin
2. Özellik dalınızı açın (`git checkout -b feature/AmazingFeature`)
3. Değişikliklerinizi commit edin (`git commit -m 'feat: add AmazingFeature'`)
4. Dalı push edin (`git push origin feature/AmazingFeature`)
5. Bir Pull Request açın

### En çok katkı verenler:

<a href="https://github.com/akiciemir/pixel/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=akiciemir/pixel" alt="contrib.rocks image" />
</a>

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="license"></a>

## Lisans

GPL-3.0 lisansıyla dağıtılır. Ayrıntılar için [`LICENSE.md`](LICENSE.md) dosyasına bakın.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="contact"></a>

## İletişim

Emir Akıcı - [akici.is-a.dev](https://akici.is-a.dev) - [@akiciemir](https://github.com/akiciemir)

Proje Bağlantısı: [https://github.com/akiciemir/pixel](https://github.com/akiciemir/pixel)

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="acknowledgments"></a>

## Teşekkürler

* [egui](https://github.com/emilk/egui)
* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Img Shields](https://shields.io)

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

[contributors-shield]: https://img.shields.io/github/contributors/akiciemir/pixel.svg?style=for-the-badge
[contributors-url]: https://github.com/akiciemir/pixel/graphs/contributors
[forks-shield]: https://img.shields.io/github/forks/akiciemir/pixel.svg?style=for-the-badge
[forks-url]: https://github.com/akiciemir/pixel/network/members
[stars-shield]: https://img.shields.io/github/stars/akiciemir/pixel.svg?style=for-the-badge
[stars-url]: https://github.com/akiciemir/pixel/stargazers
[issues-shield]: https://img.shields.io/github/issues/akiciemir/pixel.svg?style=for-the-badge
[issues-url]: https://github.com/akiciemir/pixel/issues
[license-shield]: https://img.shields.io/github/license/akiciemir/pixel.svg?style=for-the-badge
[license-url]: https://github.com/akiciemir/pixel/blob/main/LICENSE.md
[Rust-badge]: https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white
[Rust-url]: https://www.rust-lang.org/
[egui-badge]: https://img.shields.io/badge/egui-1E1E1E?style=for-the-badge&logo=rust&logoColor=white
[egui-url]: https://github.com/emilk/egui
