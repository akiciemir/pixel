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
    Screen color picker for Windows. Live magnifier, palettes, color harmonies, shades, WCAG contrast.
    <br />
    <a href="#usage"><strong>Explore the docs »</strong></a>
    <br />
    <br />
    <a href="https://github.com/akiciemir/pixel/releases/latest">Download</a>
    &middot;
    <a href="https://github.com/akiciemir/pixel/issues/new?labels=bug">Report Bug</a>
    &middot;
    <a href="https://github.com/akiciemir/pixel/issues/new?labels=enhancement">Request Feature</a>
    <br />
    English | <a href="README.tr.md">Türkçe</a>
  </p>
</div>

<details>
  <summary>Table of Contents</summary>
  <ol>
    <li><a href="#about-the-project">About The Project</a><ul><li><a href="#built-with">Built With</a></li></ul></li>
    <li><a href="#getting-started">Getting Started</a><ul><li><a href="#prerequisites">Prerequisites</a></li><li><a href="#installation">Installation</a></li></ul></li>
    <li><a href="#usage">Usage</a></li>
    <li><a href="#roadmap">Roadmap</a></li>
    <li><a href="#contributing">Contributing</a></li>
    <li><a href="#license">License</a></li>
    <li><a href="#contact">Contact</a></li>
    <li><a href="#acknowledgments">Acknowledgments</a></li>
  </ol>
</details>

<a id="about-the-project"></a>

## About The Project

### Features

- Pick any pixel on the screen with a global shortcut (default `Win+Shift+C`).
- Live magnifier next to the cursor. Arrow keys move the cursor by one pixel, `Shift` + arrow by ten.
- HEX, RGB and HSL values with one-click copy. The picked color is copied automatically.
- History of the last 30 picked colors.
- Named palettes: create, rename, delete, add and remove colors.
- Palette export to CSS variables, a HEX list or JSON.
- Color harmony groups on an RGB/HSL or RYB (painter) wheel. Drag the wheel to rotate the base hue.
- 50–900 shade scale for the current color.
- WCAG 2.x contrast checker with AA and AAA results for normal and large text.
- JSON config for window size, colors, opacity, always-on-top, transparency, and background image.
- Hidden startup and Windows autostart. Open it from the Start Menu, Windows Search or a launcher such as [zest](https://github.com/akiciemir/zest).
- No Tauri and no webview.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="built-with"></a>

### Built With

* [![Rust][Rust-badge]][Rust-url]
* [![egui][egui-badge]][egui-url]

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="getting-started"></a>

## Getting Started

<a id="prerequisites"></a>

### Prerequisites

- Windows 10 version 2004 or later, or Windows 11.
- Rust stable, only when building from source.

<a id="installation"></a>

### Installation

Download the latest release, register autostart, and start Pixel:

```powershell
irm https://raw.githubusercontent.com/akiciemir/pixel/main/install.ps1 | iex
```

Or build from a clone:

```powershell
.\install.ps1 -FromSource
```

The script stops a running copy first, copies `pixel.exe` to `%LOCALAPPDATA%\pixel`, adds a Start Menu shortcut and the autostart entry, and starts Pixel in the background. Config, history and palettes from the old `%USERPROFILE%\.pixel` and `%LOCALAPPDATA%\pixel` folders move to `%USERPROFILE%\.config\aea\.pixel`. Options: `-InstallDir <path>`, `-Token <github token>` (or `GH_TOKEN`) for a private repository.

#### Uninstall

```powershell
.\uninstall.ps1
```

Stops Pixel, removes the autostart entry and the Start Menu shortcut, and deletes `%LOCALAPPDATA%\pixel` and `%USERPROFILE%\.config\aea\.pixel`. Add `-KeepData` to keep `%USERPROFILE%\.config\aea\.pixel` (history, palettes and config).

#### Build and run

```powershell
cargo build --release
.\target\release\pixel.exe
```

Started by hand, Pixel shows its window. Started with `--background` (as autostart does), it stays hidden. Only one Pixel runs at a time: starting it again, for example from Windows Search, shows the running one.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="usage"></a>

## Usage

### Color harmony rules

| Rule | Hues on the wheel | Use |
|---|---|---|
| Complementary | base, +180° | Strongest contrast. Use one color as the accent. |
| Analogous | base, ±spread (default 30°) | Calm and cohesive. Let one color dominate. |
| Triadic | base, +120°, +240° | Vivid but balanced. |
| Split complementary | base, 180° ± spread | Contrast with less tension than complementary. |
| Tetradic (rectangle) | base, +60°, +180°, +240° | Two complementary pairs. Let one hue lead. |
| Square | base, +90°, +180°, +270° | Four evenly spaced hues. Works best with one dominant hue. |
| Monochromatic | same hue, five lightness steps | Safe and elegant. |

The RGB/HSL wheel matches the hue values used in CSS and design tools: the complement of red is cyan. The RYB wheel follows the traditional painter wheel: the complement of red is green, yellow pairs with violet and blue with orange. Every rule except monochromatic keeps the saturation and lightness of the base color.

### Picking

| Input | Action |
|---|---|
| Shortcut | Start picking, or cancel if already picking |
| Left click, `Enter`, `Space` | Pick the pixel under the cursor |
| Arrow keys | Move the cursor by 1 px (`Shift`: 10 px) |
| Right click, `Esc` | Cancel |

While picking, clicks and these keys do not reach other programs. After a pick the main window opens with the new color.

In the main window, `Esc` or the close button hides the window. Pixel keeps running for the shortcut. Use **Quit** to stop it.

### Config

Config file, created on first start:

```text
%USERPROFILE%\.config\aea\.pixel\config.json
```

If the file is missing or invalid, Pixel uses defaults and does not crash. A single invalid value falls back to its own default; the other values are kept.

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

`shortcut` takes the modifiers `Win`, `Ctrl`, `Alt`, `Shift` plus one key, for example `Ctrl+Alt+P`. A key without a modifier is accepted only for `F1`–`F24`. Invalid shortcuts fall back to `Win+Shift+C`. If another program already owns the shortcut, Pixel still catches it with a keyboard hook for letters, digits and `F1`–`F24`.

`copy_format` sets what is copied after a pick: `hex`, `rgb` or `hsl`.

`width` and `height` set the window size at start, at least `720` × `540`.

`background_color` fills the window, `surface_color` fills the top bar, and `accent_color` colors the pick button and selections. `text_color` overrides the text color; `null` keeps the theme default. Colors accept `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`. A color with alpha below `ff` lets the desktop show through.

`opacity` is clamped to `0.0` through `1.0` and applies to the background color, the top bar and the background image. Swatches and text stay fully opaque, so the colors you compare stay exact. `transparent: true` removes the background and top bar fills completely. Menus and tooltips always stay opaque.

`background_image` accepts a local PNG or JPG file; missing or invalid images are skipped and logged. `background_image_fit` accepts `stretch`, `fit`, `fill`, or `center`.

Restart Pixel after editing the config.

### Data

```text
%USERPROFILE%\.config\aea\.pixel\state.json
%USERPROFILE%\.config\aea\.pixel\pixel.log
```

`state.json` stores the current color, history, palettes and the selected wheel. `pixel.log` stores shortcut, hook, background image and save errors when they occur.

### Autostart

The installer registers Pixel under:

```text
HKCU\Software\Microsoft\Windows\CurrentVersion\Run
```

Value name: `pixel`, command `"<path>\pixel.exe" --background`. No administrator rights are required.

### Tests

```powershell
cargo test
```

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="roadmap"></a>

## Roadmap

- [x] Live magnifier and HEX, RGB, HSL values
- [x] Named palettes with CSS, HEX and JSON export
- [x] Color harmonies, shade scale and WCAG contrast check
- [ ] Icon embedded in the .exe and window

See the [open issues](https://github.com/akiciemir/pixel/issues) for a full list of proposed features (and known issues).

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="contributing"></a>

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first, then:

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'feat: add AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

### Top contributors:

<a href="https://github.com/akiciemir/pixel/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=akiciemir/pixel" alt="contrib.rocks image" />
</a>

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="license"></a>

## License

Distributed under the GPL-3.0 License. See [`LICENSE.md`](LICENSE.md) for more information.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="contact"></a>

## Contact

Emir Akıcı - [akici.is-a.dev](https://akici.is-a.dev) - [@akiciemir](https://github.com/akiciemir)

Project Link: [https://github.com/akiciemir/pixel](https://github.com/akiciemir/pixel)

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="acknowledgments"></a>

## Acknowledgments

* [egui](https://github.com/emilk/egui)
* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Img Shields](https://shields.io)

<p align="right">(<a href="#readme-top">back to top</a>)</p>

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
