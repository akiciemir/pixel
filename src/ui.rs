use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::epaint::Mesh;
use egui::{
    Align, Align2, Color32, ComboBox, Frame, Key, Layout, Response, RichText, Sense, Shape, Slider,
    Stroke, StrokeKind, TextEdit, TextureHandle, Ui, Vec2, ViewportCommand, pos2, vec2,
};
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

use crate::color::{ExportFormat, Harmony, Hsl, Rgb, Wheel, contrast_ratio, export, shades, wcag};
use crate::config::{AppPaths, BackgroundImageFit, Config, append_line};
use crate::instance;
use crate::magnifier::Magnifier;
use crate::pick_hook::{PickEvent, PickHooks};
use crate::screen::{cursor_pos, pixel, set_cursor_pos};
use crate::state::State;

const STARTUP_FRAMES: u8 = 3;

const PASS: Color32 = Color32::from_rgb(0x22, 0xC5, 0x5E);
const FAIL: Color32 = Color32::from_rgb(0xEF, 0x44, 0x44);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Harmony,
    Shades,
    Contrast,
    Palettes,
}

struct Picking {
    hooks: PickHooks,
    magnifier: Option<Magnifier>,
    restore: bool,
}

pub struct PixelApp {
    config: Config,
    paths: AppPaths,
    state: State,
    dirty: bool,
    hotkey_rx: Receiver<GlobalHotKeyEvent>,
    hotkey_fired: bool,
    hotkey_ok: bool,
    visible: bool,
    placed: bool,
    startup_frames: u8,
    quitting: bool,
    picking: Option<Picking>,
    tab: Tab,
    harmony: Harmony,
    spread: f32,
    contrast_fg: Rgb,
    contrast_bg: Rgb,
    export_format: ExportFormat,
    hex_input: String,
    toast: Option<(String, Instant)>,
    pending_copy: Option<String>,
    background_image: Option<TextureHandle>,
}

fn rgb32(c: Rgb) -> Color32 {
    Color32::from_rgb(c.r, c.g, c.b)
}

impl PixelApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        config: Config,
        paths: AppPaths,
        state: State,
        hotkey_ok: bool,
        show_on_start: bool,
    ) -> PixelApp {
        let (tx, hotkey_rx) = std::sync::mpsc::channel();
        let tx = Arc::new(Mutex::new(tx));
        let ctx = cc.egui_ctx.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |event| {
            if let Ok(tx) = tx.lock() {
                let _ = tx.send(event);
            }
            ctx.request_repaint();
        }));
        apply_style(&cc.egui_ctx, &config);
        let background_image = config.background_image.as_ref().and_then(|path| {
            load_image(&cc.egui_ctx, path)
                .inspect_err(|err| {
                    let message = format!("background image {}: {err}", path.display());
                    let _ = append_line(&paths.log_file, &message);
                })
                .ok()
        });
        if show_on_start {
            instance::request_show();
        }
        PixelApp {
            hex_input: state.current.hex(),
            contrast_fg: Rgb::new(255, 255, 255),
            contrast_bg: state.current,
            config,
            paths,
            state,
            dirty: false,
            hotkey_rx,
            hotkey_fired: false,
            hotkey_ok,
            visible: false,
            placed: false,
            startup_frames: 0,
            quitting: false,
            picking: None,
            tab: Tab::Harmony,
            harmony: Harmony::Complementary,
            spread: 30.0,
            export_format: ExportFormat::Css,
            toast: None,
            pending_copy: None,
            background_image,
        }
    }

    fn show(&mut self, ctx: &egui::Context) {
        if !self.placed {
            self.placed = true;
            if let Some(screen) = primary_screen_size(ctx.pixels_per_point()) {
                let pos = (screen - vec2(self.config.width, self.config.height)) / 2.0;
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos2(
                    pos.x.max(0.0),
                    pos.y.max(0.0),
                )));
            }
        }
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        self.visible = true;
    }

    fn hide(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        self.visible = false;
    }

    fn set_current(&mut self, c: Rgb) {
        self.state.current = c;
        self.hex_input = c.hex();
        self.dirty = true;
    }

    fn copy(&mut self, ctx: &egui::Context, text: String) {
        ctx.copy_text(text.clone());
        self.toast = Some((format!("Copied {text}"), Instant::now()));
    }

    fn add_to_palette(&mut self, colors: &[Rgb]) {
        self.state.add_to_palette(colors);
        self.dirty = true;
        let name = self.state.palette().name.clone();
        self.toast = Some((format!("Added to {name}"), Instant::now()));
    }

    fn start_pick(&mut self, ctx: &egui::Context) {
        match PickHooks::install() {
            Ok(hooks) => {
                let restore = self.visible;
                if self.visible {
                    self.hide(ctx);
                }
                self.picking = Some(Picking {
                    hooks,
                    magnifier: Magnifier::create(),
                    restore,
                });
            }
            Err(err) => {
                let _ = append_line(&self.paths.log_file, &format!("pick hooks failed: {err}"));
                self.toast = Some(("Screen picking is unavailable".to_string(), Instant::now()));
            }
        }
    }

    fn end_pick(&mut self, ctx: &egui::Context, color: Option<Rgb>) {
        let Some(picking) = self.picking.take() else {
            return;
        };
        drop(picking.hooks);
        drop(picking.magnifier);
        match color {
            Some(c) => {
                self.set_current(c);
                self.state.push_history(c);
                // Clipboard writes go through a ui pass, which runs once the window is shown.
                self.pending_copy = Some(c.format(self.config.copy_format));
                self.show(ctx);
            }
            None if picking.restore => self.show(ctx),
            None => {}
        }
    }

    fn update_pick(&mut self, ctx: &egui::Context) {
        let Some(p) = self.picking.as_mut() else {
            return;
        };
        let (mut x, mut y) = cursor_pos();
        let (dx, dy) = p.hooks.take_nudge();
        if (dx, dy) != (0, 0) {
            x += dx;
            y += dy;
            set_cursor_pos(x, y);
        }
        let color = pixel(x, y);
        if let Some(m) = &p.magnifier {
            m.update(x, y, color);
        }
        match p.hooks.take_event() {
            Some(PickEvent::Pick) => self.end_pick(ctx, Some(color)),
            Some(PickEvent::Cancel) => self.end_pick(ctx, None),
            None => {}
        }
    }

    fn header(&mut self, ui: &mut Ui) {
        let current = self.state.current;
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(84.0, 84.0), Sense::hover());
            ui.painter().rect_filled(rect, 12.0, rgb32(current));
            ui.painter().rect_stroke(
                rect,
                12.0,
                Stroke::new(1.0, Color32::from_white_alpha(30)),
                StrokeKind::Inside,
            );
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let edit = ui.add(
                        TextEdit::singleline(&mut self.hex_input)
                            .font(egui::TextStyle::Heading)
                            .desired_width(120.0),
                    );
                    if edit.changed()
                        && let Some(c) = Rgb::parse_hex(&self.hex_input)
                    {
                        self.state.current = c;
                        self.dirty = true;
                    }
                    if edit.lost_focus() {
                        self.hex_input = self.state.current.hex();
                    }
                    if ui.button("Copy").clicked() {
                        self.copy(ui.ctx(), current.hex());
                    }
                });
                for (label, text) in [("RGB", current.css_rgb()), ("HSL", current.css_hsl())] {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(label).weak().monospace());
                        ui.label(RichText::new(&text).monospace());
                        if ui.small_button("Copy").clicked() {
                            self.copy(ui.ctx(), text);
                        }
                    });
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .button("Quit")
                    .on_hover_text("Stop Pixel and its shortcut")
                    .clicked()
                {
                    self.quitting = true;
                    ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                }
                let pick =
                    egui::Button::new(RichText::new("Pick from screen").color(Color32::WHITE))
                        .fill(self.config.accent());
                if ui
                    .add(pick)
                    .on_hover_text(format!(
                        "{}  ·  click or Enter to pick, Esc to cancel, arrows to nudge",
                        self.config.shortcut
                    ))
                    .clicked()
                {
                    self.hotkey_fired = true;
                }
                let mut rgb = [current.r, current.g, current.b];
                if ui.color_edit_button_srgb(&mut rgb).changed() {
                    self.set_current(Rgb::new(rgb[0], rgb[1], rgb[2]));
                }
                if ui.button("Add to palette").clicked() {
                    self.add_to_palette(&[current]);
                }
            });
        });
        if !self.hotkey_ok {
            ui.colored_label(
                FAIL,
                format!(
                    "Shortcut \"{}\" could not be registered. Change it in {}.",
                    self.config.shortcut,
                    self.paths.config_file.display()
                ),
            );
        }
    }

    fn history(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.strong("History");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !self.state.history.is_empty() && ui.small_button("Clear").clicked() {
                    self.state.history.clear();
                    self.dirty = true;
                }
            });
        });
        if self.state.history.is_empty() {
            ui.label(RichText::new("Picked colors appear here.").weak());
        }
        let mut chosen = None;
        ui.horizontal_wrapped(|ui| {
            for c in &self.state.history {
                if swatch(ui, *c, Vec2::splat(30.0), *c == self.state.current).clicked() {
                    chosen = Some(*c);
                }
            }
        });
        if let Some(c) = chosen {
            self.set_current(c);
        }
    }

    fn color_list(&mut self, ui: &mut Ui, colors: &[Rgb], labels: Option<&[String]>) {
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            for (i, c) in colors.iter().enumerate() {
                ui.vertical(|ui| {
                    ui.set_width(76.0);
                    if swatch(ui, *c, vec2(76.0, 56.0), false)
                        .on_hover_text("Click to copy")
                        .clicked()
                    {
                        action = Some((0, *c));
                    }
                    if let Some(labels) = labels {
                        ui.label(RichText::new(&labels[i]).small().weak());
                    }
                    ui.label(RichText::new(c.hex()).monospace());
                    ui.horizontal(|ui| {
                        if ui.small_button("Use").clicked() {
                            action = Some((1, *c));
                        }
                        if ui
                            .small_button("+")
                            .on_hover_text("Add to palette")
                            .clicked()
                        {
                            action = Some((2, *c));
                        }
                    });
                });
            }
        });
        match action {
            Some((0, c)) => self.copy(ui.ctx(), c.format(self.config.copy_format)),
            Some((1, c)) => self.set_current(c),
            Some((_, c)) => self.add_to_palette(&[c]),
            None => {}
        }
        ui.add_space(6.0);
        if ui.button("Add all to palette").clicked() {
            self.add_to_palette(colors);
        }
    }

    fn harmony_tab(&mut self, ui: &mut Ui) {
        let colors = self
            .harmony
            .colors(self.state.current, self.state.wheel, self.spread);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                self.wheel(ui, &colors);
                let mut hsl = self.state.current.to_hsl();
                let s = ui.add(
                    Slider::new(&mut hsl.s, 0.0..=100.0)
                        .text("Saturation")
                        .suffix("%")
                        .integer(),
                );
                let l = ui.add(
                    Slider::new(&mut hsl.l, 0.0..=100.0)
                        .text("Lightness")
                        .suffix("%")
                        .integer(),
                );
                if s.changed() || l.changed() {
                    self.set_current(Rgb::from_hsl(hsl));
                }
            });
            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("Wheel");
                    let before = self.state.wheel;
                    ui.selectable_value(&mut self.state.wheel, Wheel::Rgb, "RGB / HSL")
                        .on_hover_text("Screen wheel: complement of red is cyan");
                    ui.selectable_value(&mut self.state.wheel, Wheel::Ryb, "RYB")
                        .on_hover_text("Painter wheel: complement of red is green");
                    self.dirty |= before != self.state.wheel;
                });
                ui.add_space(4.0);
                for h in Harmony::ALL {
                    ui.selectable_value(&mut self.harmony, h, h.name());
                }
                if matches!(
                    self.harmony,
                    Harmony::Analogous | Harmony::SplitComplementary
                ) {
                    ui.add(
                        Slider::new(&mut self.spread, 10.0..=60.0)
                            .text("Spread")
                            .suffix("°")
                            .integer(),
                    );
                }
                ui.add_space(4.0);
                ui.label(RichText::new(self.harmony.rule()).weak());
            });
        });
        ui.add_space(10.0);
        self.color_list(ui, &colors, None);
    }

    fn wheel(&mut self, ui: &mut Ui, colors: &[Rgb]) {
        let size = 250.0;
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        let center = rect.center();
        let outer = size / 2.0 - 4.0;
        let inner = outer - 30.0;
        let wheel = self.state.wheel;
        let dir = |a: f32| vec2(a.to_radians().sin(), -a.to_radians().cos());

        let mut mesh = Mesh::default();
        let steps = 180;
        for i in 0..=steps {
            let a = i as f32 * 360.0 / steps as f32;
            let c = rgb32(Rgb::from_hsl(Hsl {
                h: wheel.to_hsl_hue(a),
                s: 100.0,
                l: 50.0,
            }));
            mesh.colored_vertex(center + dir(a) * inner, c);
            mesh.colored_vertex(center + dir(a) * outer, c);
        }
        for i in 0..steps as u32 {
            let k = 2 * i;
            mesh.add_triangle(k, k + 1, k + 2);
            mesh.add_triangle(k + 1, k + 3, k + 2);
        }
        painter.add(Shape::mesh(mesh));

        let current = self.state.current;
        painter.circle_filled(center, inner - 16.0, rgb32(current));
        painter.text(
            center,
            Align2::CENTER_CENTER,
            current.hex(),
            egui::FontId::monospace(15.0),
            rgb32(current.readable_text()),
        );

        let ring = (inner + outer) / 2.0;
        let points: Vec<_> = colors
            .iter()
            .map(|c| center + dir(wheel.from_hsl_hue(c.to_hsl().h)) * ring)
            .collect();
        if points.len() > 2 {
            painter.add(Shape::closed_line(
                points.clone(),
                Stroke::new(1.5, Color32::from_white_alpha(140)),
            ));
        } else if points.len() == 2 {
            painter.line_segment(
                [points[0], points[1]],
                Stroke::new(1.5, Color32::from_white_alpha(140)),
            );
        }
        for (c, p) in colors.iter().zip(&points) {
            let r = if *c == current { 11.0 } else { 8.0 };
            painter.circle(*p, r, rgb32(*c), Stroke::new(2.0, Color32::WHITE));
            painter.circle_stroke(*p, r + 1.5, Stroke::new(1.0, Color32::BLACK));
        }

        if let Some(pos) = response.interact_pointer_pos()
            && (response.dragged() || response.clicked())
        {
            let v = pos - center;
            let angle = v.x.atan2(-v.y).to_degrees();
            let mut hsl = current.to_hsl();
            if hsl.s < 5.0 {
                hsl.s = 70.0;
            }
            if !(5.0..=95.0).contains(&hsl.l) {
                hsl.l = 50.0;
            }
            self.set_current(Rgb::from_hsl(Hsl {
                h: wheel.to_hsl_hue(angle),
                ..hsl
            }));
        }
        response.on_hover_text("Drag to rotate the base hue");
    }

    fn shades_tab(&mut self, ui: &mut Ui) {
        let scale = shades(self.state.current);
        let base_l = self.state.current.to_hsl().l;
        let nearest = scale
            .iter()
            .min_by(|a, b| {
                (a.1.to_hsl().l - base_l)
                    .abs()
                    .total_cmp(&(b.1.to_hsl().l - base_l).abs())
            })
            .map(|s| s.0);
        let labels: Vec<String> = scale
            .iter()
            .map(|(step, _)| {
                if Some(*step) == nearest {
                    format!("{step} · base")
                } else {
                    step.to_string()
                }
            })
            .collect();
        let colors: Vec<Rgb> = scale.iter().map(|s| s.1).collect();
        ui.label(RichText::new("50–900 scale with the base hue and saturation.").weak());
        ui.add_space(6.0);
        self.color_list(ui, &colors, Some(&labels));
    }

    fn contrast_tab(&mut self, ui: &mut Ui) {
        let current = self.state.current;
        for (label, slot) in [("Text", 0), ("Background", 1)] {
            ui.horizontal(|ui| {
                ui.add_sized([90.0, 20.0], egui::Label::new(label));
                let c = if slot == 0 {
                    &mut self.contrast_fg
                } else {
                    &mut self.contrast_bg
                };
                let mut rgb = [c.r, c.g, c.b];
                if ui.color_edit_button_srgb(&mut rgb).changed() {
                    *c = Rgb::new(rgb[0], rgb[1], rgb[2]);
                }
                ui.label(RichText::new(c.hex()).monospace());
                if ui.small_button("Use current").clicked() {
                    *c = current;
                }
            });
        }
        if ui.button("Swap").clicked() {
            std::mem::swap(&mut self.contrast_fg, &mut self.contrast_bg);
        }
        ui.add_space(8.0);
        let (fg, bg) = (self.contrast_fg, self.contrast_bg);
        Frame::NONE
            .fill(rgb32(bg))
            .corner_radius(10.0)
            .inner_margin(18.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("Large text sample")
                        .size(24.0)
                        .strong()
                        .color(rgb32(fg)),
                );
                ui.label(
                    RichText::new("Normal body text sample, the quick brown fox.")
                        .size(15.0)
                        .color(rgb32(fg)),
                );
            });
        ui.add_space(8.0);
        let ratio = contrast_ratio(fg, bg);
        ui.label(RichText::new(format!("{ratio:.2} : 1")).size(28.0).strong());
        let result = wcag(ratio);
        egui::Grid::new("wcag").spacing([24.0, 6.0]).show(ui, |ui| {
            for (name, need, ok) in [
                ("AA normal text", "4.5:1", result.aa_normal),
                ("AA large text", "3:1", result.aa_large),
                ("AAA normal text", "7:1", result.aaa_normal),
                ("AAA large text", "4.5:1", result.aaa_large),
            ] {
                ui.label(name);
                ui.label(RichText::new(need).weak());
                if ok {
                    ui.colored_label(PASS, "Pass");
                } else {
                    ui.colored_label(FAIL, "Fail");
                }
                ui.end_row();
            }
        });
    }

    fn palettes_tab(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let names: Vec<String> = self.state.palettes.iter().map(|p| p.name.clone()).collect();
            let before = self.state.active_palette;
            ComboBox::from_id_salt("palette")
                .selected_text(&names[self.state.active_palette])
                .show_ui(ui, |ui| {
                    for (i, name) in names.iter().enumerate() {
                        ui.selectable_value(&mut self.state.active_palette, i, name);
                    }
                });
            self.dirty |= before != self.state.active_palette;
            if ui.button("New").clicked() {
                self.state.new_palette();
                self.dirty = true;
            }
            if ui.button("Delete").clicked() {
                self.state.delete_palette();
                self.dirty = true;
            }
        });
        ui.horizontal(|ui| {
            ui.label("Name");
            if ui
                .text_edit_singleline(&mut self.state.palette().name)
                .changed()
            {
                self.dirty = true;
            }
        });
        ui.add_space(6.0);

        let colors = self.state.palette().colors.clone();
        if colors.is_empty() {
            ui.label(RichText::new("Empty. Use + or \"Add to palette\" to collect colors.").weak());
        }
        let mut remove = None;
        let mut chosen = None;
        ui.horizontal_wrapped(|ui| {
            for (i, c) in colors.iter().enumerate() {
                let r = swatch(ui, *c, Vec2::splat(48.0), *c == self.state.current);
                if r.clicked() {
                    chosen = Some(*c);
                }
                r.context_menu(|ui| {
                    if ui.button("Remove").clicked() {
                        remove = Some(i);
                    }
                });
            }
        });
        if !colors.is_empty() {
            ui.label(
                RichText::new("Click to use, right-click to remove.")
                    .small()
                    .weak(),
            );
        }
        if let Some(c) = chosen {
            self.set_current(c);
        }
        if let Some(i) = remove {
            self.state.palette().colors.remove(i);
            self.dirty = true;
        }

        ui.add_space(10.0);
        let name = self.state.palette().name.clone();
        let text = export(&name, &colors, self.export_format);
        ui.horizontal(|ui| {
            ui.strong("Export");
            ComboBox::from_id_salt("export")
                .selected_text(self.export_format.name())
                .show_ui(ui, |ui| {
                    for f in ExportFormat::ALL {
                        ui.selectable_value(&mut self.export_format, f, f.name());
                    }
                });
            if ui.button("Copy").clicked() {
                self.copy(ui.ctx(), text.clone());
            }
        });
        ui.add(
            TextEdit::multiline(&mut text.as_str())
                .code_editor()
                .desired_rows(6)
                .desired_width(f32::INFINITY),
        );
    }
}

impl eframe::App for PixelApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // ui() paints the background itself; a see-through window must start fully clear.
        if self.config.see_through() {
            [0.0; 4]
        } else {
            self.config.background().to_normalized_gamma_f32()
        }
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(50));
        // eframe shows the window after its first frames; undo that unless it was shown on purpose.
        if self.startup_frames < STARTUP_FRAMES {
            self.startup_frames += 1;
            if !self.visible {
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            }
        }
        while let Ok(event) = self.hotkey_rx.try_recv() {
            if event.state == HotKeyState::Pressed {
                self.hotkey_fired = true;
            }
        }
        self.hotkey_fired |= crate::shortcut_hook::take_pressed();
        if instance::take_show_request() {
            self.show(ctx);
        }
        // Picking lives here because eframe skips ui() while the main window is hidden.
        if std::mem::take(&mut self.hotkey_fired) {
            if self.picking.is_some() {
                self.end_pick(ctx, None);
            } else {
                self.start_pick(ctx);
            }
        }
        self.update_pick(ctx);
        if self.picking.is_some() {
            ctx.request_repaint();
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if let Some(text) = self.pending_copy.take() {
            self.copy(&ctx, text);
        }

        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.hide(&ctx);
        }
        if self.visible
            && ctx.input(|i| i.key_pressed(Key::Escape))
            && !ctx.egui_wants_keyboard_input()
        {
            self.hide(&ctx);
        }

        let window = ui.max_rect();
        ui.painter()
            .rect_filled(window, 0.0, self.config.background());
        if let Some(tex) = &self.background_image {
            let alpha = (self.config.opacity * 255.0).round() as u8;
            egui::Image::new(egui::load::SizedTexture::from_handle(tex))
                .tint(Color32::from_white_alpha(alpha))
                .paint_at(
                    ui,
                    fit_rect(window, tex.size_vec2(), self.config.background_image_fit),
                );
        }

        egui::Panel::top("header")
            .frame(Frame::NONE.fill(self.config.surface()).inner_margin(16.0))
            .show(ui, |ui| self.header(ui));
        egui::Panel::left("history")
            .exact_size(190.0)
            .resizable(false)
            .frame(Frame::NONE.inner_margin(14.0))
            .show(ui, |ui| self.history(ui));
        egui::CentralPanel::default()
            .frame(Frame::NONE.inner_margin(16.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (tab, name) in [
                        (Tab::Harmony, "Harmony"),
                        (Tab::Shades, "Shades"),
                        (Tab::Contrast, "Contrast"),
                        (Tab::Palettes, "Palettes"),
                    ] {
                        ui.selectable_value(&mut self.tab, tab, RichText::new(name).size(15.0));
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| match self.tab {
                    Tab::Harmony => self.harmony_tab(ui),
                    Tab::Shades => self.shades_tab(ui),
                    Tab::Contrast => self.contrast_tab(ui),
                    Tab::Palettes => self.palettes_tab(ui),
                });
            });

        if let Some((text, at)) = &self.toast {
            if at.elapsed() > Duration::from_millis(1600) {
                self.toast = None;
            } else {
                egui::Area::new(egui::Id::unique("toast"))
                    .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -18.0))
                    .show(&ctx, |ui| {
                        Frame::popup(ui.style()).show(ui, |ui| ui.label(text.as_str()));
                    });
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }

        if self.dirty && (self.quitting || !ctx.input(|i| i.pointer.any_down())) {
            self.dirty = false;
            if let Err(err) = self.state.save(&self.paths.state_file) {
                let _ = append_line(&self.paths.log_file, &format!("saving state failed: {err}"));
            }
        }
    }
}

fn swatch(ui: &mut Ui, c: Rgb, size: Vec2, selected: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, 6.0, rgb32(c));
    let stroke = if selected {
        Stroke::new(2.0, Color32::WHITE)
    } else if response.hovered() {
        Stroke::new(1.5, Color32::from_white_alpha(160))
    } else {
        Stroke::new(1.0, Color32::from_white_alpha(25))
    };
    painter.rect_stroke(rect, 6.0, stroke, StrokeKind::Inside);
    response.on_hover_text(c.hex())
}

fn apply_style(ctx: &egui::Context, config: &Config) {
    let mut visuals = egui::Visuals::dark();
    let opaque = |c: Color32| Color32::from_rgb(c.r(), c.g(), c.b());
    // Popups stay opaque so menus and tooltips remain readable over a see-through window.
    let surface = crate::config::parse_color(&config.surface_color).unwrap_or(Color32::BLACK);
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = opaque(surface);
    visuals.extreme_bg_color = Color32::from_rgb(0x10, 0x10, 0x13);
    visuals.selection.bg_fill = config.accent();
    visuals.override_text_color = config.text();
    visuals.window_corner_radius = 10.into();
    for w in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
        &mut visuals.widgets.noninteractive,
    ] {
        w.corner_radius = 6.into();
    }
    ctx.set_visuals(visuals);
    ctx.global_style_mut(|style| {
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.button_padding = vec2(10.0, 5.0);
    });
}

fn primary_screen_size(pixels_per_point: f32) -> Option<Vec2> {
    let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    (w > 0 && h > 0).then(|| vec2(w as f32, h as f32) / pixels_per_point.max(0.1))
}

fn load_image(ctx: &egui::Context, path: &std::path::Path) -> image::ImageResult<TextureHandle> {
    let rgba = image::open(path)?.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let pixels = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    Ok(ctx.load_texture(
        "pixel-background",
        egui::ImageData::Color(Arc::new(pixels)),
        egui::TextureOptions::LINEAR,
    ))
}

fn fit_rect(container: egui::Rect, image: Vec2, fit: BackgroundImageFit) -> egui::Rect {
    if image.x <= 0.0 || image.y <= 0.0 {
        return container;
    }
    let (sx, sy) = (container.width() / image.x, container.height() / image.y);
    let scale = match fit {
        BackgroundImageFit::Stretch => return container,
        BackgroundImageFit::Center => 1.0,
        BackgroundImageFit::Fit => sx.min(sy),
        BackgroundImageFit::Fill => sx.max(sy),
    };
    egui::Rect::from_center_size(container.center(), image * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_fit_modes() {
        let c = egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 200.0));
        let img = vec2(100.0, 100.0);
        let size = |fit| fit_rect(c, img, fit).size();
        assert_eq!(size(BackgroundImageFit::Stretch), vec2(400.0, 200.0));
        assert_eq!(size(BackgroundImageFit::Fit), vec2(200.0, 200.0));
        assert_eq!(size(BackgroundImageFit::Fill), vec2(400.0, 400.0));
        assert_eq!(size(BackgroundImageFit::Center), img);
        assert_eq!(
            fit_rect(c, img, BackgroundImageFit::Fill).center(),
            c.center()
        );
        assert_eq!(fit_rect(c, Vec2::ZERO, BackgroundImageFit::Fit), c);
    }
}
