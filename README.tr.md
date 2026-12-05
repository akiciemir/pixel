<p align="center"><img src="assets/logo.svg" width="96" alt="Pixel"></p>
<h1 align="center">Pixel</h1>
<p align="center">Windows için ekran renk seçici. Canlı büyüteç, paletler, renk uyumları, tonlar, WCAG kontrastı.</p>
<p align="center"><a href="README.md">English</a> | Türkçe</p>

---

## Özellikler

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

## Renk uyumu kuralları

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

## Renk seçme

| Girdi | İşlem |
|---|---|
| Kısayol | Seçimi başlatır, seçim sürüyorsa iptal eder |
| Sol tık, `Enter`, `Space` | İmlecin altındaki pikseli seçer |
| Ok tuşları | İmleci 1 px kaydırır (`Shift`: 10 px) |
| Sağ tık, `Esc` | İptal |

Seçim sırasında tıklamalar ve bu tuşlar diğer programlara ulaşmaz. Seçimden sonra ana pencere yeni renkle açılır.

Ana pencerede `Esc` veya kapatma düğmesi pencereyi gizler. Pixel kısayol için çalışmaya devam eder. Tamamen kapatmak için **Quit** düğmesini kullanın.

## Gereksinimler

- Windows 10 sürüm 2004 veya üstü ya da Windows 11.
- Rust stable, yalnızca kaynaktan derlerken.

## Kurulum

Son sürümü indirir, autostart kaydeder ve Pixel'i başlatır:

```powershell
irm https://raw.githubusercontent.com/akiciemir/pixel/main/install.ps1 | iex
```

Veya klonlanmış depodan derle:

```powershell
.\install.ps1 -FromSource
```

Script önce çalışan Pixel'i durdurur, `pixel.exe` dosyasını `%LOCALAPPDATA%\pixel` altına kopyalar, Başlat menüsü kısayolunu ve autostart kaydını ekler, Pixel'i arka planda başlatır. Eski `%USERPROFILE%\.pixel` ve `%LOCALAPPDATA%\pixel` klasörlerindeki config, geçmiş ve paletler `%USERPROFILE%\.config\aea\.pixel` altına taşınır. Seçenekler: `-InstallDir <yol>`, özel depo için `-Token <github token>` (veya `GH_TOKEN`).

## Kaldırma

```powershell
.\uninstall.ps1
```

Pixel'i durdurur, autostart kaydını ve Başlat menüsü kısayolunu siler, `%LOCALAPPDATA%\pixel` ve `%USERPROFILE%\.config\aea\.pixel` klasörlerini siler. `%USERPROFILE%\.config\aea\.pixel` (geçmiş, paletler ve config) kalsın istersen `-KeepData` ekle.

## Derleme ve çalıştırma

```powershell
cargo build --release
.\target\release\pixel.exe
```

Elle başlatılınca Pixel penceresini gösterir. `--background` ile başlatılınca (autostart böyle başlatır) gizli kalır. Aynı anda tek Pixel çalışır: örneğin Windows Arama'dan yeniden başlatmak çalışan Pixel'i gösterir.

## Config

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

## Veri

```text
%USERPROFILE%\.config\aea\.pixel\state.json
%USERPROFILE%\.config\aea\.pixel\pixel.log
```

`state.json` geçerli rengi, geçmişi, paletleri ve seçili çarkı tutar. `pixel.log` kısayol, kanca, arka plan fotoğrafı ve kaydetme hatalarını oluştuklarında tutar.

## Autostart

Kurulum Pixel'i şuraya kaydeder:

```text
HKCU\Software\Microsoft\Windows\CurrentVersion\Run
```

Değer adı: `pixel`, komut `"<yol>\pixel.exe" --background`. Yönetici yetkisi gerekmez.

## Testler

```powershell
cargo test
```

## Katkı

Bkz. [CONTRIBUTING.md](CONTRIBUTING.md).

## Lisans

GPL-3.0. Bkz. [LICENSE.md](LICENSE.md).

## Depo

https://github.com/akiciemir/pixel
