#![windows_subsystem = "windows"]

use global_hotkey::GlobalHotKeyManager;

use pixel::config::{AppPaths, Config, DEFAULT_SHORTCUT, MIN_SIZE, append_line, parse_hotkey};
use pixel::instance::{self, BACKGROUND_ARG};
use pixel::shortcut_hook::ShortcutHook;
use pixel::state::State;
use pixel::ui::PixelApp;

fn main() {
    let background = std::env::args().any(|arg| arg == BACKGROUND_ARG);
    if !instance::claim(background) {
        return;
    }

    let paths = AppPaths::from_env();
    if !paths.config_file.exists() {
        let _ = Config::save_default(&paths.config_file);
    }
    let config = Config::load(&paths.config_file);
    let log = |message: &str| {
        let _ = append_line(&paths.log_file, message);
    };

    let hotkey = parse_hotkey(&config.shortcut).or_else(|| {
        log(&format!(
            "invalid shortcut {:?}, using {DEFAULT_SHORTCUT}",
            config.shortcut
        ));
        parse_hotkey(DEFAULT_SHORTCUT)
    });
    let manager = GlobalHotKeyManager::new()
        .inspect_err(|err| log(&format!("hotkey manager failed: {err}")))
        .ok();
    let hotkey_ok = match (&manager, hotkey) {
        (Some(manager), Some(hotkey)) => manager
            .register(hotkey)
            .inspect_err(|err| log(&format!("registering {} failed: {err}", config.shortcut)))
            .is_ok(),
        _ => false,
    };
    let shortcut_hook = match hotkey {
        Some(hotkey) if !hotkey_ok => ShortcutHook::install(hotkey)
            .inspect_err(|err| log(&format!("shortcut hook failed: {err}")))
            .ok(),
        _ => None,
    };
    let hotkey_ok = hotkey_ok || shortcut_hook.is_some();

    let state = State::load(&paths.state_file);
    let viewport = egui::ViewportBuilder::default()
        .with_title("Pixel")
        .with_app_id("pixel")
        .with_visible(false)
        .with_transparent(config.see_through())
        .with_inner_size([config.width, config.height])
        .with_min_inner_size(MIN_SIZE)
        // eframe shows the window after its first frame; off-screen keeps that frame unseen.
        .with_position([-32000.0, -32000.0]);
    let viewport = match eframe::icon_data::from_png_bytes(include_bytes!("../assets/pixel.png")) {
        Ok(icon) => viewport.with_icon(icon),
        Err(_) => viewport,
    };
    let viewport = if config.always_on_top {
        viewport.with_always_on_top()
    } else {
        viewport
    };
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Pixel",
        options,
        Box::new(move |cc| {
            Ok(Box::new(PixelApp::new(
                cc,
                config,
                paths,
                state,
                hotkey_ok,
                !background,
            )))
        }),
    );
    drop(manager);
    drop(shortcut_hook);
}
