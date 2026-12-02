use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Hue in degrees [0, 360), saturation and lightness in percent [0, 100].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsl {
    pub h: f32,
    pub s: f32,
    pub l: f32,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Rgb {
        Rgb { r, g, b }
    }

    pub fn hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn parse_hex(s: &str) -> Option<Rgb> {
        let s = s.trim();
        let s = s.strip_prefix('#').unwrap_or(s);
        if !s.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let full: String = match s.len() {
            3 => s.chars().flat_map(|c| [c, c]).collect(),
            6 => s.to_string(),
            _ => return None,
        };
        let v = u32::from_str_radix(&full, 16).ok()?;
        Some(Rgb::new((v >> 16) as u8, (v >> 8) as u8, v as u8))
    }

    pub fn css_rgb(self) -> String {
        format!("rgb({}, {}, {})", self.r, self.g, self.b)
    }

    pub fn css_hsl(self) -> String {
        let hsl = self.to_hsl();
        format!(
            "hsl({}, {}%, {}%)",
            hsl.h.round() as i32 % 360,
            hsl.s.round() as i32,
            hsl.l.round() as i32
        )
    }

    pub fn format(self, format: CopyFormat) -> String {
        match format {
            CopyFormat::Hex => self.hex(),
            CopyFormat::Rgb => self.css_rgb(),
            CopyFormat::Hsl => self.css_hsl(),
        }
    }

    pub fn to_hsl(self) -> Hsl {
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        let d = max - min;
        if d == 0.0 {
            return Hsl {
                h: 0.0,
                s: 0.0,
                l: l * 100.0,
            };
        }
        let s = d / (1.0 - (2.0 * l - 1.0).abs());
        let h = if max == r {
            60.0 * ((g - b) / d).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
        Hsl {
            h: h.rem_euclid(360.0),
            s: s * 100.0,
            l: l * 100.0,
        }
    }

    pub fn from_hsl(hsl: Hsl) -> Rgb {
        let h = hsl.h.rem_euclid(360.0);
        let s = (hsl.s / 100.0).clamp(0.0, 1.0);
        let l = (hsl.l / 100.0).clamp(0.0, 1.0);
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
        let m = l - c / 2.0;
        let (r, g, b) = match (h / 60.0) as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let to_u8 = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
        Rgb::new(to_u8(r), to_u8(g), to_u8(b))
    }

    /// WCAG 2.x relative luminance.
    pub fn luminance(self) -> f32 {
        let channel = |c: u8| {
            let c = c as f32 / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
    }

    /// Black or white, whichever reads better on top of this color.
    pub fn readable_text(self) -> Rgb {
        if contrast_ratio(self, Rgb::new(0, 0, 0)) >= contrast_ratio(self, Rgb::new(255, 255, 255))
        {
            Rgb::new(0, 0, 0)
        } else {
            Rgb::new(255, 255, 255)
        }
    }
}

impl Serialize for Rgb {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.hex())
    }
}

impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Rgb, D::Error> {
        let s = String::deserialize(deserializer)?;
        Rgb::parse_hex(&s).ok_or_else(|| serde::de::Error::custom(format!("invalid color {s:?}")))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CopyFormat {
    #[default]
    Hex,
    Rgb,
    Hsl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Wheel {
    #[default]
    Rgb,
    Ryb,
}

// Piecewise-linear map between the RYB (painter) wheel and the RGB/HSL wheel: (ryb, rgb) degrees.
const RYB_STOPS: [(f32, f32); 7] = [
    (0.0, 0.0),
    (60.0, 30.0),
    (120.0, 60.0),
    (180.0, 120.0),
    (240.0, 240.0),
    (300.0, 285.0),
    (360.0, 360.0),
];

fn map_stops(h: f32, from: impl Fn((f32, f32)) -> f32, to: impl Fn((f32, f32)) -> f32) -> f32 {
    let h = h.rem_euclid(360.0);
    for pair in RYB_STOPS.windows(2) {
        let (a, b) = (from(pair[0]), from(pair[1]));
        if h <= b {
            let t = (h - a) / (b - a);
            return (to(pair[0]) + t * (to(pair[1]) - to(pair[0]))).rem_euclid(360.0);
        }
    }
    h
}

pub fn ryb_to_rgb_hue(h: f32) -> f32 {
    map_stops(h, |p| p.0, |p| p.1)
}

pub fn rgb_to_ryb_hue(h: f32) -> f32 {
    map_stops(h, |p| p.1, |p| p.0)
}

impl Wheel {
    /// Position of an HSL hue on this wheel.
    pub fn from_hsl_hue(self, h: f32) -> f32 {
        match self {
            Wheel::Rgb => h.rem_euclid(360.0),
            Wheel::Ryb => rgb_to_ryb_hue(h),
        }
    }

    /// HSL hue at a position on this wheel.
    pub fn to_hsl_hue(self, angle: f32) -> f32 {
        match self {
            Wheel::Rgb => angle.rem_euclid(360.0),
            Wheel::Ryb => ryb_to_rgb_hue(angle),
        }
    }

    pub fn rotate(self, color: Rgb, degrees: f32) -> Rgb {
        let hsl = color.to_hsl();
        let angle = self.from_hsl_hue(hsl.h) + degrees;
        Rgb::from_hsl(Hsl {
            h: self.to_hsl_hue(angle),
            ..hsl
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harmony {
    Complementary,
    Analogous,
    Triadic,
    SplitComplementary,
    Tetradic,
    Square,
    Monochromatic,
}

impl Harmony {
    pub const ALL: [Harmony; 7] = [
        Harmony::Complementary,
        Harmony::Analogous,
        Harmony::Triadic,
        Harmony::SplitComplementary,
        Harmony::Tetradic,
        Harmony::Square,
        Harmony::Monochromatic,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Harmony::Complementary => "Complementary",
            Harmony::Analogous => "Analogous",
            Harmony::Triadic => "Triadic",
            Harmony::SplitComplementary => "Split complementary",
            Harmony::Tetradic => "Tetradic (rectangle)",
            Harmony::Square => "Square",
            Harmony::Monochromatic => "Monochromatic",
        }
    }

    pub fn rule(self) -> &'static str {
        match self {
            Harmony::Complementary => {
                "Opposite hue, 180° away. Highest contrast; use one as the accent."
            }
            Harmony::Analogous => {
                "Neighbours on the wheel. Calm and cohesive; pick one to dominate."
            }
            Harmony::Triadic => "Three hues 120° apart. Vivid but balanced.",
            Harmony::SplitComplementary => {
                "Base plus the two neighbours of its complement. Contrast with less tension."
            }
            Harmony::Tetradic => "Two complementary pairs 60° apart. Rich; let one hue lead.",
            Harmony::Square => "Four hues 90° apart. Works best with one dominant hue.",
            Harmony::Monochromatic => "One hue in several lightness steps. Safe and elegant.",
        }
    }

    /// Wheel offsets in degrees from the base hue. `spread` only affects analogous and split complementary.
    pub fn offsets(self, spread: f32) -> Vec<f32> {
        match self {
            Harmony::Complementary => vec![0.0, 180.0],
            Harmony::Analogous => vec![-spread, 0.0, spread],
            Harmony::Triadic => vec![0.0, 120.0, 240.0],
            Harmony::SplitComplementary => vec![0.0, 180.0 - spread, 180.0 + spread],
            Harmony::Tetradic => vec![0.0, 60.0, 180.0, 240.0],
            Harmony::Square => vec![0.0, 90.0, 180.0, 270.0],
            Harmony::Monochromatic => vec![0.0],
        }
    }

    pub fn colors(self, base: Rgb, wheel: Wheel, spread: f32) -> Vec<Rgb> {
        if self == Harmony::Monochromatic {
            return monochromatic(base);
        }
        self.offsets(spread)
            .into_iter()
            .map(|o| {
                if o == 0.0 {
                    base
                } else {
                    wheel.rotate(base, o)
                }
            })
            .collect()
    }
}

/// Five lightness steps 15 points apart around the base, shifted to stay within 10..90.
pub fn monochromatic(base: Rgb) -> Vec<Rgb> {
    let hsl = base.to_hsl();
    let start = (hsl.l - 30.0).clamp(10.0, 30.0);
    (0..5)
        .map(|i| {
            let l = start + 15.0 * i as f32;
            if (l - hsl.l).abs() < 0.5 {
                base
            } else {
                Rgb::from_hsl(Hsl { l, ..hsl })
            }
        })
        .collect()
}

pub const SHADE_STEPS: [(u16, f32); 10] = [
    (50, 95.0),
    (100, 90.0),
    (200, 80.0),
    (300, 70.0),
    (400, 60.0),
    (500, 50.0),
    (600, 40.0),
    (700, 30.0),
    (800, 20.0),
    (900, 10.0),
];

/// Tailwind-style 50..900 scale keeping the base hue and saturation.
pub fn shades(base: Rgb) -> Vec<(u16, Rgb)> {
    let hsl = base.to_hsl();
    SHADE_STEPS
        .iter()
        .map(|&(step, l)| (step, Rgb::from_hsl(Hsl { l, ..hsl })))
        .collect()
}

pub fn contrast_ratio(a: Rgb, b: Rgb) -> f32 {
    let (la, lb) = (a.luminance(), b.luminance());
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WcagResult {
    pub aa_normal: bool,
    pub aa_large: bool,
    pub aaa_normal: bool,
    pub aaa_large: bool,
}

pub fn wcag(ratio: f32) -> WcagResult {
    WcagResult {
        aa_normal: ratio >= 4.5,
        aa_large: ratio >= 3.0,
        aaa_normal: ratio >= 7.0,
        aaa_large: ratio >= 4.5,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat {
    Css,
    HexList,
    Json,
}

impl ExportFormat {
    pub const ALL: [ExportFormat; 3] =
        [ExportFormat::Css, ExportFormat::HexList, ExportFormat::Json];

    pub fn name(self) -> &'static str {
        match self {
            ExportFormat::Css => "CSS variables",
            ExportFormat::HexList => "HEX list",
            ExportFormat::Json => "JSON",
        }
    }
}

pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() {
        "color".to_string()
    } else {
        out
    }
}

pub fn export(name: &str, colors: &[Rgb], format: ExportFormat) -> String {
    match format {
        ExportFormat::Css => {
            let prefix = slug(name);
            let mut out = String::from(":root {\n");
            for (i, c) in colors.iter().enumerate() {
                out.push_str(&format!("  --{prefix}-{}: {};\n", i + 1, c.hex()));
            }
            out.push('}');
            out
        }
        ExportFormat::HexList => colors
            .iter()
            .map(|c| c.hex())
            .collect::<Vec<_>>()
            .join("\n"),
        ExportFormat::Json => serde_json::json!({ "name": name, "colors": colors }).to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Rgb = Rgb::new(255, 0, 0);

    fn hue(c: Rgb) -> f32 {
        c.to_hsl().h
    }

    #[test]
    fn hex_round_trip_and_short_form() {
        assert_eq!(Rgb::parse_hex("#1a2B3c"), Some(Rgb::new(0x1A, 0x2B, 0x3C)));
        assert_eq!(Rgb::parse_hex("fa0"), Some(Rgb::new(0xFF, 0xAA, 0x00)));
        assert_eq!(Rgb::new(1, 2, 255).hex(), "#0102FF");
        assert_eq!(Rgb::parse_hex("#12345"), None);
        assert_eq!(Rgb::parse_hex("zzzzzz"), None);
        assert_eq!(Rgb::parse_hex("+fffff"), None);
        assert_eq!(Rgb::parse_hex("##abc"), None);
    }

    #[test]
    fn hsl_round_trip_all_cube_corners_and_grays() {
        for v in (0..=255).step_by(17) {
            for c in [
                Rgb::new(v, 0, 0),
                Rgb::new(v, v, v),
                Rgb::new(255, v, 0),
                Rgb::new(0, v, 255),
                Rgb::new(v, 128, 255 - v),
            ] {
                assert_eq!(Rgb::from_hsl(c.to_hsl()), c, "{c:?}");
            }
        }
    }

    #[test]
    fn css_strings() {
        assert_eq!(RED.css_rgb(), "rgb(255, 0, 0)");
        assert_eq!(RED.css_hsl(), "hsl(0, 100%, 50%)");
        assert_eq!(
            Rgb::new(0, 0, 255).format(CopyFormat::Hsl),
            "hsl(240, 100%, 50%)"
        );
    }

    #[test]
    fn rgb_wheel_complement_is_cyan() {
        let c = Harmony::Complementary.colors(RED, Wheel::Rgb, 30.0);
        assert_eq!(c, vec![RED, Rgb::new(0, 255, 255)]);
    }

    #[test]
    fn ryb_wheel_follows_painter_pairs() {
        assert_eq!(Wheel::Ryb.rotate(RED, 180.0), Rgb::new(0, 255, 0));
        assert!((hue(Wheel::Ryb.rotate(Rgb::new(255, 255, 0), 180.0)) - 285.0).abs() < 1.0);
        assert!((hue(Wheel::Ryb.rotate(Rgb::new(0, 0, 255), 180.0)) - 30.0).abs() < 1.0);
    }

    #[test]
    fn ryb_hue_maps_are_inverse() {
        for h in 0..360 {
            let h = h as f32;
            assert!((ryb_to_rgb_hue(rgb_to_ryb_hue(h)) - h).abs() < 0.01, "{h}");
        }
    }

    #[test]
    fn harmony_counts_and_offsets() {
        let base = Rgb::new(30, 144, 255);
        let counts = [2, 3, 3, 3, 4, 4, 5];
        for (h, n) in Harmony::ALL.iter().zip(counts) {
            let colors = h.colors(base, Wheel::Rgb, 30.0);
            assert_eq!(colors.len(), n, "{h:?}");
            assert!(colors.contains(&base), "{h:?} keeps base");
        }
        let tri = Harmony::Triadic.colors(base, Wheel::Rgb, 30.0);
        let d = (hue(tri[1]) - hue(base)).rem_euclid(360.0);
        assert!((d - 120.0).abs() < 2.0, "{d}");
    }

    #[test]
    fn monochromatic_stays_in_range_without_duplicates() {
        for base in [
            Rgb::new(250, 250, 255),
            Rgb::new(5, 0, 10),
            RED,
            Rgb::new(128, 128, 128),
        ] {
            let m = monochromatic(base);
            let mut ls: Vec<f32> = m.iter().map(|c| c.to_hsl().l).collect();
            ls.dedup_by(|a, b| (*a - *b).abs() < 5.0);
            assert_eq!(ls.len(), 5, "{base:?} {m:?}");
            assert!(m.iter().all(|c| {
                let l = c.to_hsl().l;
                (9.0..=91.0).contains(&l) || *c == base
            }));
        }
    }

    #[test]
    fn shades_scale_gets_darker() {
        let s = shades(Rgb::new(59, 130, 246));
        assert_eq!(s.len(), 10);
        assert!(
            s.windows(2)
                .all(|w| w[0].1.luminance() > w[1].1.luminance())
        );
    }

    #[test]
    fn wcag_contrast_reference_values() {
        let black = Rgb::new(0, 0, 0);
        let white = Rgb::new(255, 255, 255);
        assert!((contrast_ratio(black, white) - 21.0).abs() < 0.01);
        assert!((contrast_ratio(white, white) - 1.0).abs() < 0.001);
        let r = contrast_ratio(Rgb::new(0x76, 0x76, 0x76), white);
        assert!((r - 4.54).abs() < 0.02, "{r}");
        assert_eq!(
            wcag(r),
            WcagResult {
                aa_normal: true,
                aa_large: true,
                aaa_normal: false,
                aaa_large: true
            }
        );
        assert_eq!(Rgb::new(250, 250, 0).readable_text(), black);
        assert_eq!(Rgb::new(20, 20, 120).readable_text(), white);
    }

    #[test]
    fn export_formats() {
        let colors = [RED, Rgb::new(0, 0, 255)];
        assert_eq!(
            export("My Brand!", &colors, ExportFormat::Css),
            ":root {\n  --my-brand-1: #FF0000;\n  --my-brand-2: #0000FF;\n}"
        );
        assert_eq!(
            export("x", &colors, ExportFormat::HexList),
            "#FF0000\n#0000FF"
        );
        assert_eq!(
            export("x", &colors, ExportFormat::Json),
            r##"{"colors":["#FF0000","#0000FF"],"name":"x"}"##
        );
        assert_eq!(slug("  ***  "), "color");
    }
}
