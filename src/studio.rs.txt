use eframe::egui;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use crate::effects::{render_live, render_still};
use crate::maths::{cos, sin, wrap_angle};
use crate::model::AppModel;
use crate::poses::{Act, Animator};
use crate::renderer::Surface;
use crate::rig::Rig;
use crate::style::{Accessory, Animal, Pattern, Style};
use crate::toys::Plaything;

const PALETTE: [&str; 9] = ["050505", "FFFFFF", "8A5A3C", "F08A2C", "F3CB57", "D8382E", "F2A0B5", "8E4FD0", "3E86D0"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum UiTheme {
    Dark,
    Light,
    NewYear,
}

impl UiTheme {
    fn from_id(id: &str) -> Self {
        match id {
            "light" => Self::Light,
            "newyear" => Self::NewYear,
            _ => Self::Dark,
        }
    }
    fn id(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::NewYear => "newyear",
        }
    }
    fn label(self, ru: bool) -> &'static str {
        match (self, ru) {
            (Self::Dark, true) => "Тёмная",
            (Self::Dark, false) => "Black",
            (Self::Light, true) => "Светлая",
            (Self::Light, false) => "White",
            (Self::NewYear, true) => "Новый год",
            (Self::NewYear, false) => "New Year",
        }
    }
    fn is_dark(self) -> bool {
        !matches!(self, Self::Light)
    }
}

pub struct StudioApp {
    pub model: Arc<Mutex<AppModel>>,
    anim: Animator,
    act: Act,
    bones: bool,
    tab: usize,
    import_buf: String,
    status_msg: Option<(String, Instant)>,
    start_time: Instant,
    last_frame: Instant,
    stage_surf: Option<Surface>,
    stage_tex: Option<egui::TextureHandle>,
    thumbs: HashMap<String, egui::TextureHandle>,
}

impl StudioApp {
    pub fn new(cc: &eframe::CreationContext<'_>, model: Arc<Mutex<AppModel>>) -> Self {
        let mut anim = Animator::default();
        anim.play(Act::Idle, true);

        let theme = UiTheme::from_id(&model.lock().unwrap().set.look);
        Self::apply_theme(&cc.egui_ctx, theme.is_dark());

        let now = Instant::now();
        Self {
            model,
            anim,
            act: Act::Idle,
            bones: false,
            tab: 0,
            import_buf: String::new(),
            status_msg: None,
            start_time: now,
            last_frame: now,
            stage_surf: None,
            stage_tex: None,
            thumbs: HashMap::new(),
        }
    }

    fn apply_theme(ctx: &egui::Context, dark: bool) {
        let mut visuals = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        visuals.window_rounding = egui::Rounding::same(14.0);
        visuals.widgets.noninteractive.rounding = egui::Rounding::same(10.0);
        visuals.widgets.inactive.rounding = egui::Rounding::same(10.0);
        visuals.widgets.hovered.rounding = egui::Rounding::same(10.0);
        visuals.widgets.active.rounding = egui::Rounding::same(10.0);
        ctx.set_visuals(visuals);
    }

    fn play(&mut self, a: Act) {
        self.act = a;
        if a == Act::Play {
            self.anim.toys = self.model.lock().unwrap().set.toy;
        }
        self.anim.play(a, true);
    }

    fn thumb(&mut self, ctx: &egui::Context, s: &Style) -> egui::TextureHandle {
        let key = format!("{:?}", s);
        if let Some(tex) = self.thumbs.get(&key) {
            return tex.clone();
        }
        let crop = if s.animal == Animal::Picture { (52.0, 40.0, 136.0, 136.0) } else { (52.0, 38.0, 142.0, 142.0) };
        let scale = 96.0 / crop.2;
        let surf = render_still(s, Act::Idle, 0.0, -2.2, scale, crop, 0.0);
        let img = bgra_to_color_image(&surf);
        let tex = ctx.load_texture(&key, img, egui::TextureOptions::LINEAR);
        if self.thumbs.len() > 150 { self.thumbs.clear(); }
        self.thumbs.insert(key, tex.clone());
        tex
    }
}

impl eframe::App for StudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().clamp(0.001, 0.05);
        let elapsed = (now - self.start_time).as_secs_f32();
        self.last_frame = now;

        self.anim.gait = if self.act == Act::Run { 2.7 } else { 1.5 };
        self.anim.step(dt);
        if self.act.duration().is_some() && self.anim.finished() {
            self.play(Act::Idle);
        }

        let (theme, cur_style, enabled, has_yarn, ru) = {
            let m = self.model.lock().unwrap();
            (UiTheme::from_id(&m.set.look), m.current(), m.set.enabled, m.has_yarn, m.set.lang == "ru")
        };
        Self::apply_theme(ctx, theme.is_dark());

        let (page_bg, side_bg, card_bg, tile_bg, border_col, accent, accent_ink, ink, soft_ink) = match theme {
            UiTheme::Dark => (
                egui::Color32::from_rgb(14, 14, 17),
                egui::Color32::from_rgb(20, 20, 24),
                egui::Color32::from_rgb(27, 27, 32),
                egui::Color32::from_rgb(38, 38, 45),
                egui::Color32::from_rgb(46, 46, 55),
                egui::Color32::from_rgb(245, 245, 247),
                egui::Color32::from_rgb(14, 14, 17),
                egui::Color32::from_rgb(242, 242, 246),
                egui::Color32::from_rgb(142, 142, 154),
            ),
            UiTheme::Light => (
                egui::Color32::from_rgb(244, 244, 247),
                egui::Color32::from_rgb(236, 236, 241),
                egui::Color32::from_rgb(255, 255, 255),
                egui::Color32::from_rgb(234, 234, 240),
                egui::Color32::from_rgb(218, 218, 226),
                egui::Color32::from_rgb(18, 18, 21),
                egui::Color32::from_rgb(255, 255, 255),
                egui::Color32::from_rgb(18, 18, 21),
                egui::Color32::from_rgb(110, 110, 122),
            ),
            UiTheme::NewYear => (
                egui::Color32::from_rgb(11, 20, 34),
                egui::Color32::from_rgb(16, 28, 47),
                egui::Color32::from_rgb(22, 37, 60),
                egui::Color32::from_rgb(33, 52, 82),
                egui::Color32::from_rgb(48, 73, 112),
                egui::Color32::from_rgb(245, 196, 81),
                egui::Color32::from_rgb(16, 22, 34),
                egui::Color32::from_rgb(244, 247, 252),
                egui::Color32::from_rgb(154, 176, 208),
            ),
        };
        let stroke = egui::Stroke::new(1.0, border_col);

        egui::SidePanel::left("nav_sidebar")
            .exact_width(196.0)
            .resizable(false)
            .frame(egui::Frame::none().fill(side_bg).stroke(stroke).inner_margin(egui::Margin::symmetric(14.0, 16.0)))
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.heading(egui::RichText::new("NekoCursor").size(20.0).strong().color(ink));
                    ui.label(egui::RichText::new(if ru { "Студия питомца" } else { "Desktop Companion" }).size(11.5).color(soft_ink));
                    ui.add_space(14.0);

                    let nav_items: [(&str, &str); 7] = [
                        ("Персонажи", "Characters"),
                        ("Окрас", "Coat"),
                        ("Мордочка", "Face"),
                        ("Пропорции", "Shape"),
                        ("Аксессуары", "Extras"),
                        ("Стикер", "Sticker"),
                        ("Курсор и ПК", "System"),
                    ];
                    let pic = cur_style.animal == Animal::Picture;
                    if pic && self.tab >= 2 && self.tab <= 4 {
                        self.tab = 1;
                    }

                    for (i, (label_ru, label_en)) in nav_items.iter().enumerate() {
                        if pic && i >= 2 && i <= 4 { continue; }
                        let active = self.tab == i;
                        let lbl = if ru { *label_ru } else { *label_en };
                        let btn = egui::Button::new(
                            egui::RichText::new(lbl)
                                .size(13.0)
                                .strong()
                                .color(if active { accent_ink } else { ink }),
                        )
                        .min_size(egui::vec2(ui.available_width(), 34.0))
                        .fill(if active { accent } else { egui::Color32::TRANSPARENT })
                        .stroke(if active { egui::Stroke::NONE } else { stroke })
                        .rounding(10.0);
                        if ui.add(btn).clicked() {
                            self.tab = i;
                        }
                        ui.add_space(4.0);
                    }

                    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                        let on_lbl = if enabled {
                            if ru { "Питомец: ВКЛ" } else { "Companion: ON" }
                        } else if ru {
                            "Питомец: ВЫКЛ"
                        } else {
                            "Companion: OFF"
                        };
                        if ui.add(
                            egui::Button::new(egui::RichText::new(on_lbl).size(13.0).strong().color(if enabled { accent_ink } else { ink }))
                                .min_size(egui::vec2(ui.available_width(), 36.0))
                                .fill(if enabled { accent } else { card_bg })
                                .stroke(stroke)
                                .rounding(11.0),
                        ).clicked() {
                            let mut m = self.model.lock().unwrap();
                            m.set.enabled = !m.set.enabled;
                            m.save();
                        }

                        ui.add_space(6.0);
                        let yarn_lbl = if has_yarn {
                            if ru { "Убрать клубок" } else { "Hide yarn" }
                        } else if ru {
                            "Бросить клубок"
                        } else {
                            "Throw yarn"
                        };
                        if ui.add(
                            egui::Button::new(egui::RichText::new(yarn_lbl).size(12.5).color(ink))
                                .min_size(egui::vec2(ui.available_width(), 32.0))
                                .fill(card_bg)
                                .stroke(stroke)
                                .rounding(10.0),
                        ).clicked() {
                            self.model.lock().unwrap().toggle_yarn_req = true;
                        }

                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                            for t in [UiTheme::Dark, UiTheme::Light, UiTheme::NewYear] {
                                let active = t == theme;
                                if ui.add(
                                    egui::Button::new(egui::RichText::new(t.label(ru)).size(11.0).strong().color(if active { accent_ink } else { soft_ink }))
                                        .fill(if active { accent } else { card_bg })
                                        .stroke(if active { egui::Stroke::NONE } else { stroke })
                                        .rounding(8.0),
                                ).clicked() {
                                    let mut m = self.model.lock().unwrap();
                                    m.set.look = t.id().into();
                                    m.save();
                                }
                            }
                        });

                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            for (code, lbl) in [("ru", "RU"), ("en", "EN")] {
                                let active = (code == "ru") == ru;
                                if ui.add(
                                    egui::Button::new(egui::RichText::new(lbl).size(11.5).strong().color(if active { accent_ink } else { soft_ink }))
                                        .min_size(egui::vec2(80.0, 26.0))
                                        .fill(if active { accent } else { card_bg })
                                        .stroke(if active { egui::Stroke::NONE } else { stroke })
                                        .rounding(8.0),
                                ).clicked() {
                                    let mut m = self.model.lock().unwrap();
                                    m.set.lang = code.into();
                                    m.save();
                                }
                            }
                        });
                    });
                });
            });

        egui::SidePanel::right("inspector")
            .exact_width(340.0)
            .resizable(false)
            .frame(egui::Frame::none().fill(page_bg).inner_margin(egui::Margin::symmetric(14.0, 14.0)))
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(card_bg)
                    .stroke(stroke)
                    .rounding(16.0)
                    .inner_margin(14.0)
                    .show(ui, |ui| {
                        ui.set_min_height(ui.available_height());
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            ui.style_mut().visuals.override_text_color = Some(ink);
                            match self.tab {
                                0 => self.characters_form(ctx, ui, ru, &cur_style, accent, tile_bg, accent_ink, ink, soft_ink, stroke),
                                6 => self.cursor_form(ui, ru, accent, tile_bg, accent_ink, ink, soft_ink, stroke),
                                _ => self.style_form(ui, self.tab, ru, &cur_style, accent, tile_bg, accent_ink, ink, soft_ink, stroke),
                            }
                        });
                    });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(page_bg).inner_margin(egui::Margin::symmetric(14.0, 14.0)))
            .show(ctx, |ui| {
                if theme == UiTheme::NewYear {
                    let r = ui.max_rect();
                    let painter = ui.painter_at(r);
                    for i in 0..38 {
                        let fi = i as f32;
                        let speed = 26.0 + (fi * 17.0) % 28.0;
                        let x_base = ((fi * 97.3) % r.width().max(1.0)) + r.left();
                        let sway = sin(elapsed * 1.4 + fi * 0.9) * 14.0;
                        let y = r.top() + ((elapsed * speed + fi * 43.0) % r.height().max(1.0));
                        let rad = 1.6 + (fi % 3.0) * 0.8;
                        let alpha = 70 + ((i * 23) % 110) as u8;
                        painter.circle_filled(
                            egui::pos2(x_base + sway, y),
                            rad,
                            egui::Color32::from_rgba_unmultiplied(235, 244, 255, alpha),
                        );
                    }
                    let lights = [
                        egui::Color32::from_rgb(235, 82, 82),
                        egui::Color32::from_rgb(245, 196, 81),
                        egui::Color32::from_rgb(88, 204, 132),
                        egui::Color32::from_rgb(96, 178, 245),
                    ];
                    let cols = 10;
                    for i in 0..cols {
                        let t = (i as f32 + 0.5) / cols as f32;
                        let lx = r.left() + r.width() * t;
                        let ly = r.top() + 8.0 + cos(t * 3.14159) * 6.0;
                        let c = lights[i % lights.len()];
                        let pulse = 0.65 + 0.35 * sin(elapsed * 3.2 + i as f32 * 1.1);
                        painter.circle_filled(
                            egui::pos2(lx, ly),
                            5.5,
                            egui::Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (45.0 * pulse) as u8),
                        );
                        painter.circle_filled(
                            egui::pos2(lx, ly),
                            2.6,
                            egui::Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (220.0 * pulse) as u8),
                        );
                    }
                }

                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(&cur_style.display_name(ru)).size(18.0).strong().color(ink));
                    ui.label(egui::RichText::new(if ru { "Потяни мышкой, чтобы покрутить" } else { "Drag to rotate 360°" }).size(11.5).color(soft_ink));

                    let stage_w = 360.0f32;
                    let stage_h = 310.0f32;
                    let ppp = ctx.pixels_per_point();
                    let scale = (stage_w / Rig::CANVAS_W) * ppp;
                    let pw = (Rig::CANVAS_W * scale).round() as i32;
                    let ph = (Rig::CANVAS_H * scale).round() as i32;

                    let need = self.stage_surf.as_ref().map_or(true, |s| s.w != pw || s.h != ph);
                    if need {
                        self.stage_surf = Some(Surface::new(pw, ph));
                    }
                    let surf = self.stage_surf.as_mut().unwrap();
                    render_live(surf, &self.anim, &cur_style, scale, 0.0, 0.0, self.bones);
                    let img = bgra_to_color_image(surf);
                    match &mut self.stage_tex {
                        Some(tex) => tex.set(img, egui::TextureOptions::LINEAR),
                        None => self.stage_tex = Some(ctx.load_texture("stage", img, egui::TextureOptions::LINEAR)),
                    }

                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(stage_w, stage_h), egui::Sense::drag());
                    if resp.dragged() {
                        self.anim.heading = wrap_angle(self.anim.heading + resp.drag_delta().x * 0.015);
                    }
                    let podium_col = match theme {
                        UiTheme::Dark => egui::Color32::from_white_alpha(12),
                        UiTheme::Light => egui::Color32::from_black_alpha(12),
                        UiTheme::NewYear => egui::Color32::from_rgba_unmultiplied(245, 196, 81, 22),
                    };
                    ui.painter().circle_filled(
                        egui::pos2(rect.center().x, rect.bottom() - 72.0),
                        105.0,
                        podium_col,
                    );
                    if let Some(tex) = &self.stage_tex {
                        egui::Image::new((tex.id(), egui::vec2(stage_w, stage_h))).paint_at(ui, rect);
                    }

                    egui::Frame::none()
                        .fill(card_bg)
                        .stroke(stroke)
                        .rounding(14.0)
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui.add(egui::Button::new(egui::RichText::new(if ru { "Сброс ракурса" } else { "Reset view" }).size(11.5).color(ink))
                                    .fill(tile_bg).stroke(stroke).rounding(8.0)).clicked()
                                {
                                    self.anim.heading = -2.3;
                                }
                                let bone_btn = ui.add(egui::Button::new(egui::RichText::new(if ru { "Скелет" } else { "Bones" }).size(11.5).color(if self.bones { accent_ink } else { ink }))
                                    .fill(if self.bones { accent } else { tile_bg })
                                    .stroke(if self.bones { egui::Stroke::NONE } else { stroke })
                                    .rounding(8.0));
                                if bone_btn.clicked() && cur_style.animal != Animal::Picture {
                                    self.bones = !self.bones;
                                }
                            });
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                                for a in Act::ALL {
                                    let on = self.act == a;
                                    if ui.add(egui::Button::new(egui::RichText::new(act_label(a, ru)).size(11.5).color(if on { accent_ink } else { ink }))
                                        .fill(if on { accent } else { tile_bg })
                                        .stroke(if on { egui::Stroke::NONE } else { stroke })
                                        .rounding(8.0))
                                        .clicked()
                                    {
                                        self.play(a);
                                        self.model.lock().unwrap().sound(a);
                                    }
                                }
                            });
                        });
                });
            });

        ctx.request_repaint();
    }
}

impl StudioApp {
    fn characters_form(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, ru: bool, cur_style: &Style, accent: egui::Color32, tile: egui::Color32, accent_ink: egui::Color32, ink: egui::Color32, soft_ink: egui::Color32, stroke: egui::Stroke) {
        ui.heading(if ru { "Персонажи" } else { "Characters" });
        ui.add_space(6.0);

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
            if ui.add(egui::Button::new(egui::RichText::new(if ru { "Рандом" } else { "Surprise" }).size(12.0).color(ink)).fill(tile).stroke(stroke)).clicked() {
                self.model.lock().unwrap().add(Style::surprise());
            }
            if ui.add(egui::Button::new(egui::RichText::new(if ru { "Копия" } else { "Duplicate" }).size(12.0).color(ink)).fill(tile).stroke(stroke)).clicked() {
                self.model.lock().unwrap().duplicate();
            }
            if ui.add(egui::Button::new(egui::RichText::new(if ru { "Экспорт кода" } else { "Export code" }).size(12.0).color(ink)).fill(tile).stroke(stroke)).clicked() {
                let code = self.model.lock().unwrap().export_code();
                ctx.copy_text(code);
                self.status_msg = Some((if ru { "Код скопирован в буфер!" } else { "Code copied to clipboard!" }.into(), Instant::now()));
            }
            if !cur_style.is_builtin() {
                if ui.add(egui::Button::new(egui::RichText::new(if ru { "Удалить" } else { "Delete" }).size(12.0).color(ink)).fill(tile).stroke(stroke)).clicked() {
                    self.model.lock().unwrap().remove(&cur_style.id);
                }
            }
        });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.import_buf).desired_width(195.0).hint_text(if ru { "Вставь код стиля..." } else { "Paste style code..." }));
            if ui.add(egui::Button::new(egui::RichText::new(if ru { "Импорт" } else { "Import" }).size(12.0).color(ink)).fill(tile).stroke(stroke)).clicked() {
                let ok = self.model.lock().unwrap().import_code(&self.import_buf);
                if ok {
                    self.import_buf.clear();
                    self.status_msg = Some((if ru { "Персонаж загружен!" } else { "Character imported!" }.into(), Instant::now()));
                } else {
                    self.status_msg = Some((if ru { "Неверный код" } else { "Invalid code" }.into(), Instant::now()));
                }
            }
        });

        if let Some((msg, at)) = &self.status_msg {
            if at.elapsed().as_secs_f32() < 3.0 {
                ui.label(egui::RichText::new(msg).size(11.5).color(soft_ink));
            }
        }

        ui.add_space(8.0);
        let all = self.model.lock().unwrap().all_styles();
        egui::Grid::new("char_grid").spacing([8.0, 8.0]).show(ui, |ui| {
            for (idx, st) in all.iter().enumerate() {
                let is_sel = st.id == cur_style.id;
                let tex = self.thumb(ctx, st);
                let frame = egui::Frame::none()
                    .fill(if is_sel { accent } else { tile })
                    .stroke(if is_sel { egui::Stroke::NONE } else { stroke })
                    .rounding(12.0)
                    .inner_margin(6.0);
                let resp = frame.show(ui, |ui| {
                    ui.set_width(132.0);
                    ui.vertical_centered(|ui| {
                        ui.image((tex.id(), egui::vec2(68.0, 68.0)));
                        ui.label(egui::RichText::new(&st.display_name(ru)).size(12.0).strong().color(if is_sel { accent_ink } else { ink }));
                    });
                }).response.interact(egui::Sense::click());
                if resp.clicked() {
                    self.model.lock().unwrap().select(&st.id);
                }
                if idx % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    }

    fn style_form(&mut self, ui: &mut egui::Ui, tab: usize, ru: bool, s: &Style, accent: egui::Color32, tile: egui::Color32, accent_ink: egui::Color32, ink: egui::Color32, soft_ink: egui::Color32, stroke: egui::Stroke) {
        let heading = match (tab, ru) {
            (1, true) => "Окрас",
            (1, false) => "Coat",
            (2, true) => "Мордочка",
            (2, false) => "Face",
            (3, true) => "Пропорции",
            (3, false) => "Shape",
            (4, true) => "Аксессуары",
            (4, false) => "Extras",
            (_, true) => "Стикер и голос",
            (_, false) => "Sticker",
        };
        ui.heading(heading);
        ui.add_space(8.0);
        match tab {
            1 => {
                ui.label(if ru { "Имя" } else { "Name" });
                let mut name = s.name.clone();
                if ui.text_edit_singleline(&mut name).changed() && !name.is_empty() {
                    self.model.lock().unwrap().edit(|x| x.name = name);
                }
                if s.is_builtin() {
                    ui.label(egui::RichText::new(if ru { "Изменение создаст вашу копию." } else { "Editing creates a custom copy." }).size(11.5).color(soft_ink));
                }
                ui.add_space(8.0);
                ui.label(if ru { "Зверёк" } else { "Character" });
                ui.horizontal_wrapped(|ui| {
                    for a in Animal::ALL {
                        let on = s.animal == a;
                        if ui.add(egui::Button::new(egui::RichText::new(animal_label(a, ru)).color(if on { accent_ink } else { ink }))
                            .fill(if on { accent } else { tile })
                            .stroke(if on { egui::Stroke::NONE } else { stroke })).clicked()
                        {
                            self.model.lock().unwrap().edit(|x| {
                                if x.word == x.animal.word() { x.word = a.word().into(); }
                                if a == Animal::Fox { x.fluff = 2.4; } else if x.animal == Animal::Fox { x.fluff = 1.0; }
                                x.animal = a;
                            });
                        }
                    }
                });
                if s.animal == Animal::Picture { return; }
                ui.add_space(8.0);
                ui.label(if ru { "Узор шерсти" } else { "Pattern" });
                ui.horizontal_wrapped(|ui| {
                    for p in Pattern::ALL {
                        let on = s.pattern == p;
                        if ui.add(egui::Button::new(egui::RichText::new(pattern_label(p, ru)).color(if on { accent_ink } else { ink }))
                            .fill(if on { accent } else { tile })
                            .stroke(if on { egui::Stroke::NONE } else { stroke })).clicked()
                        {
                            self.model.lock().unwrap().edit(|x| x.pattern = p);
                        }
                    }
                });
                ui.add_space(8.0);
                self.tint_picker(ui, if ru { "Основной цвет" } else { "Main colour" }, &s.fur, ink, |x, h| x.fur = h);
                if s.pattern != Pattern::Solid || s.animal == Animal::Bear {
                    self.tint_picker(ui, if ru { "Второй цвет" } else { "Second colour" }, &s.fur2, ink, |x, h| x.fur2 = h);
                }
                self.tint_picker(ui, if ru { "Внутри ушек" } else { "Inside ears" }, &s.inner, ink, |x, h| x.inner = h);
            }
            2 => {
                self.style_slider(ui, if ru { "Размер глаз" } else { "Eye size" }, s.eye_size, 0.6..=1.4, |x, v| x.eye_size = v);
                self.style_slider(ui, if ru { "Размер зрачков" } else { "Pupil size" }, s.pupil_size, 0.3..=0.95, |x, v| x.pupil_size = v);
                self.tint_picker(ui, if ru { "Цвет глаз" } else { "Eyes" }, &s.eye, ink, |x, h| x.eye = h);
                self.tint_picker(ui, if ru { "Цвет зрачков" } else { "Pupils" }, &s.pupil, ink, |x, h| x.pupil = h);
                if matches!(s.animal, Animal::Cat | Animal::Bunny | Animal::Bear) {
                    let mut nose = s.nose;
                    if ui.checkbox(&mut nose, if ru { "Розовый носик" } else { "Pink nose" }).changed() {
                        self.model.lock().unwrap().edit(|x| x.nose = nose);
                    }
                }
            }
            3 => {
                self.style_slider(ui, if ru { "Пухлость тела" } else { "Body" }, s.chub, 0.8..=1.35, |x, v| x.chub = v);
                self.style_slider(ui, if ru { "Размер головы" } else { "Head" }, s.head, 0.8..=1.25, |x, v| x.head = v);
                self.style_slider(ui, if ru { "Длина ушей" } else { "Ears" }, s.ears, 0.5..=1.5, |x, v| x.ears = v);
                self.style_slider(ui, if ru { "Длина хвоста" } else { "Tail" }, s.tail, 0.4..=1.3, |x, v| x.tail = v);
                if !matches!(s.animal, Animal::Bunny | Animal::Bear) {
                    self.style_slider(ui, if ru { "Пушистость" } else { "Fluff" }, s.fluff, 0.8..=3.0, |x, v| x.fluff = v);
                }
            }
            4 => {
                ui.label(if ru { "Надето" } else { "Wearing" });
                ui.horizontal_wrapped(|ui| {
                    for acc in Accessory::ALL {
                        let on = s.accessory == acc;
                        if ui.add(egui::Button::new(egui::RichText::new(acc_label(acc, ru)).color(if on { accent_ink } else { ink }))
                            .fill(if on { accent } else { tile })
                            .stroke(if on { egui::Stroke::NONE } else { stroke })).clicked()
                        {
                            self.model.lock().unwrap().edit(|x| x.accessory = acc);
                        }
                    }
                });
                if s.accessory != Accessory::None {
                    ui.add_space(8.0);
                    self.tint_picker(ui, if ru { "Цвет аксессуара" } else { "Accessory colour" }, &s.accessory_color, ink, |x, h| x.accessory_color = h);
                }
            }
            _ => {
                self.style_slider(ui, if ru { "Толщина обводки" } else { "Outline width" }, s.outline_width, 0.0..=2.0, |x, v| x.outline_width = v);
                self.tint_picker(ui, if ru { "Цвет обводки" } else { "Outline colour" }, &s.outline, ink, |x, h| x.outline = h);
                ui.label(if ru { "Фраза в облачке" } else { "Speech bubble text" });
                let mut word = s.word.clone();
                if ui.text_edit_singleline(&mut word).changed() && !word.is_empty() {
                    self.model.lock().unwrap().edit(|x| x.word = word.chars().take(10).collect());
                }
                ui.add_space(6.0);
                self.tint_picker(ui, if ru { "Сердечки, звёзды и следы" } else { "Hearts, stars & prints" }, &s.accent, ink, |x, h| x.accent = h);
            }
        }
    }

    fn cursor_form(&mut self, ui: &mut egui::Ui, ru: bool, accent: egui::Color32, tile: egui::Color32, accent_ink: egui::Color32, ink: egui::Color32, soft_ink: egui::Color32, stroke: egui::Stroke) {
        ui.heading(if ru { "Курсор и система" } else { "Cursor & System" });
        ui.add_space(8.0);
        let mut changed = false;
        let mut play_toy = None;
        let mut play_meow = false;

        {
            let mut m = self.model.lock().unwrap();
            ui.label(if ru { "Размер питомца" } else { "Size" });
            changed |= ui.add(egui::Slider::new(&mut m.set.size, 36.0..=150.0).show_value(false)).changed();
            ui.label(if ru { "Прозрачность" } else { "Opacity" });
            changed |= ui.add(egui::Slider::new(&mut m.set.opacity, 0.3..=1.0).show_value(false)).changed();
            ui.separator();

            ui.label(if ru { "Игрушка при простое" } else { "Plaything when idle" });
            ui.horizontal_wrapped(|ui| {
                for t in Plaything::ALL {
                    let on = m.set.toy == t;
                    if ui.add(egui::Button::new(egui::RichText::new(toy_label(t, ru)).color(if on { accent_ink } else { ink }))
                        .fill(if on { accent } else { tile })
                        .stroke(if on { egui::Stroke::NONE } else { stroke })).clicked()
                    {
                        m.set.toy = t;
                        changed = true;
                        if t != Plaything::None { play_toy = Some(t); }
                    }
                }
            });
            ui.separator();

            changed |= ui.checkbox(&mut m.set.hide_pointer, if ru { "Скрывать системную стрелку" } else { "Hide normal arrow" }).changed();
            if m.set.hide_pointer {
                changed |= ui.checkbox(&mut m.set.show_dot, if ru { "Показывать точку вместо стрелки" } else { "Show small dot" }).changed();
            }
            changed |= ui.checkbox(&mut m.set.hide_typing, if ru { "Прятать во время печати" } else { "Hide while typing" }).changed();
            changed |= ui.checkbox(&mut m.set.naps, if ru { "Засыпать при бездействии" } else { "Take naps when idle" }).changed();
            changed |= ui.checkbox(&mut m.set.paw_prints, if ru { "Следы лапок при быстром беге" } else { "Paw prints when running" }).changed();
            ui.separator();

            changed |= ui.checkbox(&mut m.set.autostart, if ru { "Запускать вместе с Windows" } else { "Launch at Windows startup" }).changed();
            changed |= ui.checkbox(&mut m.set.start_minimized, if ru { "Запускать сразу в трей" } else { "Start minimized to tray" }).changed();
            ui.separator();

            if ui.checkbox(&mut m.set.sounds, if ru { "Звуковые эффекты" } else { "Sound effects" }).changed() {
                changed = true;
                play_meow = m.set.sounds;
            }
            if m.set.sounds {
                ui.label(if ru { "Громкость" } else { "Volume" });
                if ui.add(egui::Slider::new(&mut m.set.sound_volume, 0.05..=1.0).show_value(false)).changed() {
                    changed = true;
                    play_meow = true;
                }
            }
            if changed { m.save(); }
            if play_meow { m.sound(Act::Meow); }
        }

        if let Some(t) = play_toy {
            self.anim.toys = t;
            self.play(Act::Play);
        }

        ui.separator();
        ui.label(egui::RichText::new(if ru { "Реагирует на:" } else { "Reacts to:" }).strong());
        ui.label(egui::RichText::new(if ru {
            "• Клики и перетаскивание мышью\n• Прокрутку колёсиком (кувырок)\n• Изменение громкости Windows\n• Тряску мышкой (мурлычет / кружится)\n• Простой (играет и засыпает)"
        } else {
            "• Clicks & dragging\n• Mouse wheel scrolling\n• System volume changes\n• Gentle shake (purr) & hard shake (dizzy)\n• Idle time (plays with toys & sleeps)"
        }).size(11.5).color(soft_ink));
    }

    fn style_slider<F: FnOnce(&mut Style, f32)>(&mut self, ui: &mut egui::Ui, label: &str, mut val: f32, range: std::ops::RangeInclusive<f32>, put: F) {
        ui.label(label);
        if ui.add(egui::Slider::new(&mut val, range).show_value(false)).changed() {
            self.model.lock().unwrap().edit(|x| put(x, val));
        }
        ui.add_space(4.0);
    }

    fn tint_picker<F: Fn(&mut Style, String)>(&mut self, ui: &mut egui::Ui, label: &str, cur_hex: &str, ink: egui::Color32, put: F) {
        ui.label(label);
        ui.horizontal_wrapped(|ui| {
            let (r, g, b) = Style::rgb(cur_hex);
            let mut rgb = [r, g, b];
            if ui.color_edit_button_srgb(&mut rgb).changed() {
                let hex = format!("{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
                self.model.lock().unwrap().edit(|x| put(x, hex));
            }
            for hex in PALETTE {
                let col = hex_color(hex);
                let is_cur = cur_hex.eq_ignore_ascii_case(hex);
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                ui.painter().circle_filled(rect.center(), 9.5, col);
                if is_cur {
                    ui.painter().circle_stroke(rect.center(), 11.0, egui::Stroke::new(2.0, ink));
                }
                if resp.clicked() {
                    self.model.lock().unwrap().edit(|x| put(x, hex.to_string()));
                }
            }
        });
        ui.add_space(6.0);
    }
}

fn act_label(a: Act, ru: bool) -> &'static str {
    if !ru { return a.label(); }
    match a {
        Act::Idle => "Стоит",
        Act::Walk => "Идёт",
        Act::Run => "Бежит",
        Act::Sit => "Сидит",
        Act::Loading => "Ждёт",
        Act::Sleep => "Спит",
        Act::Wake => "Просыпается",
        Act::LeftPaw => "Левая лапка",
        Act::RightPaw => "Правая лапка",
        Act::BothPaws => "Обе лапки",
        Act::Drag => "Тянет",
        Act::Fall => "Кружится",
        Act::Purr => "Мурлычет",
        Act::Stretch => "Потягушки",
        Act::Meow => "Мяу",
        Act::Roll => "Кувырок",
        Act::Play => "Играет",
    }
}

fn animal_label(a: Animal, ru: bool) -> &'static str {
    if !ru { return a.label(); }
    match a {
        Animal::Cat => "Кот",
        Animal::Fox => "Лиса",
        Animal::Bunny => "Кролик",
        Animal::Bear => "Мишка",
        Animal::Dog => "Щенок",
        Animal::Picture => "Стикер",
    }
}

fn pattern_label(p: Pattern, ru: bool) -> &'static str {
    if !ru { return p.label(); }
    match p {
        Pattern::Solid => "Однотонный",
        Pattern::Tabby => "Полосатый",
        Pattern::Tuxedo => "Смокинг",
        Pattern::Patches => "Пятна",
        Pattern::Points => "Сиамский",
        Pattern::Spots => "Крапинки",
    }
}

fn acc_label(a: Accessory, ru: bool) -> &'static str {
    if !ru { return a.label(); }
    match a {
        Accessory::None => "Нет",
        Accessory::Collar => "Ошейник",
        Accessory::Bow => "Бантик",
        Accessory::Santa => "Шапка Санты",
        Accessory::Crown => "Корона",
        Accessory::Glasses => "Очки",
        Accessory::Halo => "Нимб",
    }
}

fn toy_label(t: Plaything, ru: bool) -> &'static str {
    if !ru { return t.label(); }
    match t {
        Plaything::None => "Нет",
        Plaything::Any => "Случайная",
        Plaything::Yarn => "Клубок",
        Plaything::Mouse => "Мышка",
        Plaything::Feather => "Пёрышко",
        Plaything::Fish => "Рыбка",
    }
}

fn hex_color(hex: &str) -> egui::Color32 {
    let (r, g, b) = Style::rgb(hex);
    egui::Color32::from_rgb(r, g, b)
}

fn bgra_to_color_image(s: &Surface) -> egui::ColorImage {
    let bgra = s.pixels();
    let mut rgba = vec![0u8; (s.w * s.h * 4) as usize];
    for i in 0..(s.w * s.h) as usize {
        let (b, g, r, a) = (bgra[i * 4], bgra[i * 4 + 1], bgra[i * 4 + 2], bgra[i * 4 + 3]);
        if a > 0 {
            rgba[i * 4] = ((r as u16 * 255) / a as u16).min(255) as u8;
            rgba[i * 4 + 1] = ((g as u16 * 255) / a as u16).min(255) as u8;
            rgba[i * 4 + 2] = ((b as u16 * 255) / a as u16).min(255) as u8;
        }
        rgba[i * 4 + 3] = a;
    }
    egui::ColorImage::from_rgba_unmultiplied([s.w as usize, s.h as usize], &rgba)
}
