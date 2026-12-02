use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::color::{Rgb, Wheel};

pub const HISTORY_LIMIT: usize = 30;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Palette {
    pub name: String,
    pub colors: Vec<Rgb>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub current: Rgb,
    pub history: Vec<Rgb>,
    pub palettes: Vec<Palette>,
    pub active_palette: usize,
    pub wheel: Wheel,
}

impl Default for State {
    fn default() -> State {
        State {
            current: Rgb::new(0x3B, 0x82, 0xF6),
            history: Vec::new(),
            palettes: vec![Palette {
                name: "Palette 1".to_string(),
                colors: Vec::new(),
            }],
            active_palette: 0,
            wheel: Wheel::Rgb,
        }
    }
}

impl State {
    pub fn load(path: &Path) -> State {
        let mut state: State = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if state.palettes.is_empty() {
            state.palettes = State::default().palettes;
        }
        state.active_palette = state.active_palette.min(state.palettes.len() - 1);
        state
    }

    // Written to a temp file first so a crash mid-write cannot wipe saved palettes.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(
            &tmp,
            serde_json::to_string_pretty(self).map_err(std::io::Error::other)?,
        )?;
        std::fs::rename(tmp, path)
    }

    pub fn push_history(&mut self, color: Rgb) {
        self.history.retain(|c| *c != color);
        self.history.insert(0, color);
        self.history.truncate(HISTORY_LIMIT);
    }

    pub fn palette(&mut self) -> &mut Palette {
        &mut self.palettes[self.active_palette]
    }

    pub fn add_to_palette(&mut self, colors: &[Rgb]) {
        let palette = self.palette();
        for c in colors {
            if !palette.colors.contains(c) {
                palette.colors.push(*c);
            }
        }
    }

    pub fn new_palette(&mut self) {
        let mut n = self.palettes.len() + 1;
        while self
            .palettes
            .iter()
            .any(|p| p.name == format!("Palette {n}"))
        {
            n += 1;
        }
        self.palettes.push(Palette {
            name: format!("Palette {n}"),
            colors: Vec::new(),
        });
        self.active_palette = self.palettes.len() - 1;
    }

    pub fn delete_palette(&mut self) {
        self.palettes.remove(self.active_palette);
        if self.palettes.is_empty() {
            self.palettes = State::default().palettes;
        }
        self.active_palette = self.active_palette.min(self.palettes.len() - 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_moves_repeats_to_front_and_caps() {
        let mut s = State::default();
        for i in 0..40 {
            s.push_history(Rgb::new(i, 0, 0));
        }
        s.push_history(Rgb::new(20, 0, 0));
        assert_eq!(s.history.len(), HISTORY_LIMIT);
        assert_eq!(s.history[0], Rgb::new(20, 0, 0));
        assert_eq!(
            s.history
                .iter()
                .filter(|c| **c == Rgb::new(20, 0, 0))
                .count(),
            1
        );
    }

    #[test]
    fn palettes_never_empty_and_index_valid() {
        let mut s = State::default();
        s.new_palette();
        s.new_palette();
        assert_eq!(s.palettes.len(), 3);
        assert_eq!(s.active_palette, 2);
        s.add_to_palette(&[Rgb::new(1, 1, 1), Rgb::new(1, 1, 1), Rgb::new(2, 2, 2)]);
        assert_eq!(s.palette().colors.len(), 2);
        for _ in 0..5 {
            s.delete_palette();
            assert!(s.active_palette < s.palettes.len());
        }
        assert_eq!(s.palettes.len(), 1);
    }

    #[test]
    fn save_load_round_trip_and_bad_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        assert_eq!(State::load(&path), State::default());
        let mut s = State::default();
        s.push_history(Rgb::new(9, 8, 7));
        s.add_to_palette(&[Rgb::new(1, 2, 3)]);
        s.wheel = Wheel::Ryb;
        s.save(&path).unwrap();
        assert_eq!(State::load(&path), s);
        std::fs::write(&path, r#"{"palettes":[],"active_palette":7}"#).unwrap();
        let loaded = State::load(&path);
        assert_eq!((loaded.palettes.len(), loaded.active_palette), (1, 0));
    }
}
