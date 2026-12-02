use std::io::Write;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use egui::Color32;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::color::CopyFormat;
use crate::shortcut_hook::virtual_key;

pub const DEFAULT_SHORTCUT: &str = "Win+Shift+C";
pub const MIN_SIZE: [f32; 2] = [720.0, 540.0];
const MAX_SIDE: f32 = 4000.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BackgroundImageFit {
    #[default]
    Stretch,
    Fit,
    Fill,
    Center,
}

impl BackgroundImageFit {
    fn parse(s: &str) -> BackgroundImageFit {
        match s.trim().to_ascii_lowercase().as_str() {
            "fit" => BackgroundImageFit::Fit,
            "fill" => BackgroundImageFit::Fill,
            "center" => BackgroundImageFit::Center,
            _ => BackgroundImageFit::Stretch,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Config {
    pub shortcut: String,
    pub copy_format: CopyFormat,
    pub width: f32,
    pub height: f32,
    pub always_on_top: bool,
    pub transparent: bool,
    pub opacity: f32,
    pub background_color: String,
    pub surface_color: String,
    pub accent_color: String,
    pub text_color: Option<String>,
    pub background_image: Option<PathBuf>,
    pub background_image_fit: BackgroundImageFit,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            shortcut: DEFAULT_SHORTCUT.to_string(),
            copy_format: CopyFormat::Hex,
            width: 880.0,
            height: 640.0,
            always_on_top: false,
            transparent: false,
            opacity: 1.0,
            background_color: "#16161a".to_string(),
            surface_color: "#1f1f25".to_string(),
            accent_color: "#3b82f6".to_string(),
            text_color: None,
            background_image: None,
            background_image_fit: BackgroundImageFit::Stretch,
        }
    }
}

fn field<T: DeserializeOwned>(obj: &Map<String, Value>, key: &str) -> Option<T> {
    obj.get(key)
        .cloned()
        .and_then(|v| serde_json::from_value(v).ok())
}

impl Config {
    /// Each key is read on its own, so one bad value falls back to its default without resetting the rest.
    pub fn load(path: &Path) -> Config {
        let d = Config::default();
        let obj: Map<String, Value> = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let color = |key: &str| field::<String>(&obj, key).filter(|s| parse_color(s).is_some());
        let number = |key: &str| field::<f32>(&obj, key).filter(|v| v.is_finite());
        Config {
            shortcut: field(&obj, "shortcut").unwrap_or(d.shortcut),
            copy_format: field(&obj, "copy_format").unwrap_or(d.copy_format),
            width: number("width").map_or(d.width, |v| v.clamp(MIN_SIZE[0], MAX_SIDE)),
            height: number("height").map_or(d.height, |v| v.clamp(MIN_SIZE[1], MAX_SIDE)),
            always_on_top: field(&obj, "always_on_top").unwrap_or(d.always_on_top),
            transparent: field(&obj, "transparent").unwrap_or(d.transparent),
            opacity: number("opacity").map_or(d.opacity, |v| v.clamp(0.0, 1.0)),
            background_color: color("background_color").unwrap_or(d.background_color),
            surface_color: color("surface_color").unwrap_or(d.surface_color),
            accent_color: color("accent_color").unwrap_or(d.accent_color),
            text_color: color("text_color"),
            background_image: field::<String>(&obj, "background_image")
                .filter(|s| !s.trim().is_empty())
                .map(PathBuf::from),
            background_image_fit: field::<String>(&obj, "background_image_fit")
                .map_or(d.background_image_fit, |s| BackgroundImageFit::parse(&s)),
        }
    }

    pub fn save_default(path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json =
            serde_json::to_string_pretty(&Config::default()).map_err(std::io::Error::other)?;
        std::fs::write(path, json)
    }

    pub fn background(&self) -> Color32 {
        self.panel_color(&self.background_color)
    }

    pub fn surface(&self) -> Color32 {
        self.panel_color(&self.surface_color)
    }

    pub fn accent(&self) -> Color32 {
        parse_color(&self.accent_color).unwrap_or(Color32::from_rgb(0x3B, 0x82, 0xF6))
    }

    pub fn text(&self) -> Option<Color32> {
        self.text_color.as_deref().and_then(parse_color)
    }

    /// True when the desktop should show through the window.
    pub fn see_through(&self) -> bool {
        self.transparent || self.background().a() < 255 || self.surface().a() < 255
    }

    fn panel_color(&self, hex: &str) -> Color32 {
        if self.transparent {
            return Color32::TRANSPARENT;
        }
        let c = parse_color(hex).unwrap_or(Color32::from_rgb(0x16, 0x16, 0x1A));
        c.gamma_multiply(self.opacity)
    }
}

/// Parses `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`.
pub fn parse_color(s: &str) -> Option<Color32> {
    let hex = s.trim().strip_prefix('#')?;
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let full: String = match hex.len() {
        3 | 4 => hex.chars().flat_map(|c| [c, c]).collect(),
        6 | 8 => hex.to_string(),
        _ => return None,
    };
    let v = u32::from_str_radix(&full, 16).ok()?;
    let [a, b, c, d] = v.to_be_bytes();
    Some(if full.len() == 6 {
        Color32::from_rgb(b, c, d)
    } else {
        Color32::from_rgba_unmultiplied(a, b, c, d)
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub config_file: PathBuf,
    pub state_file: PathBuf,
    pub log_file: PathBuf,
}

impl AppPaths {
    pub fn from_env() -> AppPaths {
        let data_dir = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_default()
            .join(".config")
            .join("aea")
            .join(".pixel");
        AppPaths {
            config_file: data_dir.join("config.json"),
            state_file: data_dir.join("state.json"),
            log_file: data_dir.join("pixel.log"),
            data_dir,
        }
    }
}

pub fn append_line(path: &Path, line: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(file, "{line}")
}

pub fn parse_hotkey(s: &str) -> Option<HotKey> {
    let mut mods = Modifiers::empty();
    let mut key: Option<Code> = None;
    for raw in s.split('+') {
        let token = raw.trim();
        if token.is_empty() {
            return None;
        }
        match token.to_ascii_lowercase().as_str() {
            "win" | "windows" | "super" | "meta" => mods |= Modifiers::META,
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "alt" => mods |= Modifiers::ALT,
            "shift" => mods |= Modifiers::SHIFT,
            _ => {
                if key.is_some() {
                    return None;
                }
                key = Some(HotKey::from_str(token).ok()?.key);
            }
        }
    }
    let key = key?;
    // A bare letter or digit would swallow normal typing everywhere; only F-keys may stand alone.
    if mods.is_empty() && !virtual_key(key).is_some_and(|vk| vk >= 0x70) {
        return None;
    }
    Some(HotKey::new(Some(mods), key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkey_parsing() {
        assert_eq!(
            parse_hotkey("Win+Shift+C"),
            Some(HotKey::new(
                Some(Modifiers::META | Modifiers::SHIFT),
                Code::KeyC
            ))
        );
        assert_eq!(
            parse_hotkey("ctrl + alt + p"),
            Some(HotKey::new(
                Some(Modifiers::CONTROL | Modifiers::ALT),
                Code::KeyP
            ))
        );
        assert_eq!(parse_hotkey("Win+"), None);
        assert_eq!(parse_hotkey("A+B"), None);
        assert_eq!(parse_hotkey("Shift"), None);
        assert_eq!(parse_hotkey("c"), None);
        assert_eq!(
            parse_hotkey("F9"),
            Some(HotKey::new(Some(Modifiers::empty()), Code::F9))
        );
    }

    #[test]
    fn config_falls_back_to_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        assert_eq!(Config::load(&path), Config::default());
        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(Config::load(&path), Config::default());
        std::fs::write(&path, r#"{"copy_format":"rgb"}"#).unwrap();
        let c = Config::load(&path);
        assert_eq!(
            (c.shortcut.as_str(), c.copy_format),
            (DEFAULT_SHORTCUT, CopyFormat::Rgb)
        );
        let saved = dir.path().join("sub").join("c.json");
        Config::save_default(&saved).unwrap();
        assert_eq!(Config::load(&saved), Config::default());
    }

    #[test]
    fn bad_fields_fall_back_one_by_one() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        std::fs::write(
            &path,
            r##"{"width":"wide","height":100,"opacity":3,"transparent":true,
                "background_color":"#12345","accent_color":"#ff000080","text_color":"#fff",
                "background_image":"  ","background_image_fit":"FILL","copy_format":"cmyk"}"##,
        )
        .unwrap();
        let c = Config::load(&path);
        let d = Config::default();
        assert_eq!((c.width, c.height, c.opacity), (d.width, MIN_SIZE[1], 1.0));
        assert!(c.transparent && c.see_through());
        assert_eq!(c.background_color, d.background_color);
        assert_eq!(c.accent(), Color32::from_rgba_unmultiplied(255, 0, 0, 128));
        assert_eq!(c.text(), Some(Color32::WHITE));
        assert_eq!(c.background_image, None);
        assert_eq!(c.background_image_fit, BackgroundImageFit::Fill);
        assert_eq!(c.copy_format, d.copy_format);
        assert_eq!(c.background(), Color32::TRANSPARENT);
        assert!(!d.see_through());
    }

    #[test]
    fn color_parsing() {
        assert_eq!(parse_color("#1f1f1f"), Some(Color32::from_rgb(31, 31, 31)));
        assert_eq!(
            parse_color(" #abc "),
            Some(Color32::from_rgb(0xAA, 0xBB, 0xCC))
        );
        assert_eq!(parse_color("#00000000"), Some(Color32::TRANSPARENT));
        for bad in ["", "#", "1f1f1f", "#+fffff", "#ggg", "#1234567", "#ééé"] {
            assert_eq!(parse_color(bad), None, "{bad}");
        }
    }
}
