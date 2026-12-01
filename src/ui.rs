//! Оформление в стиле TVCleaner: спокойная тёмная (или светлая) палитра, один акцент,
//! плавные переходы. Все элементы нарисованы вручную, чтобы выглядеть мягко и единообразно.

use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Frame,
    Id, Layout, Margin, Painter, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2,
};

/// Цвета акцента на выбор: название и RGB.
pub const ACCENTS: [(&str, [u8; 3]); 5] = [
    ("Мятный", [0x6E, 0xE7, 0xB7]),
    ("Небесный", [0x7D, 0xB8, 0xFF]),
    ("Сиреневый", [0xB7, 0x9C, 0xFF]),
    ("Янтарный", [0xFF, 0xB8, 0x6B]),
    ("Розовый", [0xFF, 0x8F, 0xB1]),
];

#[derive(Clone, Copy)]
pub struct Colors {
    pub dark: bool,
    pub bg: Color32,
    pub surface: Color32,
    pub surface2: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    /// Соседние по кругу оттенки акцента: из них делается «переливание».
    pub accent2: Color32,
    pub accent3: Color32,
    /// Непрозрачные цвета для всплывающих окон и подсказок.
    pub solid: Color32,
    pub solid2: Color32,
    /// Полупрозрачная подложка боковой колонки.
    pub side: Color32,
    /// Акцент для текста и значков: на светлой теме темнее, чтобы читался.
    pub accent_fg: Color32,
    pub on_accent: Color32,
    pub warn: Color32,
    pub junk: Color32,
}

impl Colors {
    pub fn new(dark: bool, accent_idx: usize) -> Colors {
        let [r, g, b] = ACCENTS[accent_idx.min(ACCENTS.len() - 1)].1;
        let accent = Color32::from_rgb(r, g, b);
        if dark {
            Colors {
                dark,
                bg: Color32::from_rgb(0x0A, 0x0C, 0x13),
                surface: Color32::from_rgba_unmultiplied(255, 255, 255, 15),
                surface2: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                line: Color32::from_rgba_unmultiplied(255, 255, 255, 30),
                solid: Color32::from_rgb(0x15, 0x19, 0x22),
                solid2: Color32::from_rgb(0x1D, 0x22, 0x2D),
                side: Color32::from_rgba_unmultiplied(255, 255, 255, 9),
                text: Color32::from_rgb(0xF2, 0xF5, 0xF8),
                muted: Color32::from_rgb(0x8B, 0x96, 0xA3),
                accent,
                accent2: shift_hue(accent, 40.0),
                accent3: shift_hue(accent, -40.0),
                accent_fg: accent,
                on_accent: Color32::from_rgb(0x08, 0x0F, 0x0D),
                warn: Color32::from_rgb(0xFF, 0xC8, 0x57),
                junk: Color32::from_rgb(0xFF, 0x7A, 0x7A),
            }
        } else {
            Colors {
                dark,
                bg: Color32::from_rgb(0xF4, 0xF6, 0xFB),
                surface: Color32::from_rgba_unmultiplied(255, 255, 255, 150),
                surface2: Color32::from_rgba_unmultiplied(255, 255, 255, 190),
                line: Color32::from_rgba_unmultiplied(20, 30, 50, 26),
                solid: Color32::from_rgb(0xFF, 0xFF, 0xFF),
                solid2: Color32::from_rgb(0xF1, 0xF4, 0xF8),
                side: Color32::from_rgba_unmultiplied(255, 255, 255, 110),
                text: Color32::from_rgb(0x16, 0x1B, 0x22),
                muted: Color32::from_rgb(0x6A, 0x75, 0x82),
                accent,
                accent2: shift_hue(accent, 40.0),
                accent3: shift_hue(accent, -40.0),
                accent_fg: accent.lerp_to_gamma(Color32::BLACK, 0.45),
                on_accent: Color32::from_rgb(0x08, 0x0F, 0x0D),
                warn: Color32::from_rgb(0xC9, 0x80, 0x00),
                junk: Color32::from_rgb(0xD9, 0x45, 0x45),
            }
        }
    }
}

/// Цвет с заданной прозрачностью (0..255).
pub fn tint(c: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha)
}

fn alpha_f(k: f32, max: f32) -> u8 {
    (k.clamp(0.0, 1.0) * max) as u8
}

/// Сдвиг оттенка цвета по кругу (в градусах).
fn shift_hue(c: Color32, deg: f32) -> Color32 {
    let (r, g, b) = (
        c.r() as f32 / 255.0,
        c.g() as f32 / 255.0,
        c.b() as f32 / 255.0,
    );
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let mut h = if d == 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / d) % 6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    if h < 0.0 {
        h += 360.0;
    }
    let sat = if max == 0.0 { 0.0 } else { d / max };
    let h = (h + deg).rem_euclid(360.0);
    let k = max * sat;
    let x = k * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = max - k;
    let (r1, g1, b1) = match (h / 60.0) as u32 {
        0 => (k, x, 0.0),
        1 => (x, k, 0.0),
        2 => (0.0, k, x),
        3 => (0.0, x, k),
        4 => (x, 0.0, k),
        _ => (k, 0.0, x),
    };
    Color32::from_rgb(
        ((r1 + m) * 255.0) as u8,
        ((g1 + m) * 255.0) as u8,
        ((b1 + m) * 255.0) as u8,
    )
}

/// Цвет «перелива» по кругу: акцент → второй → третий → акцент. k от 0 до 1.
fn iridescent(c: &Colors, k: f32) -> Color32 {
    let k = k.rem_euclid(1.0) * 3.0;
    let i = k as u32;
    let f = k - i as f32;
    let (a, b) = match i {
        0 => (c.accent, c.accent2),
        1 => (c.accent2, c.accent3),
        _ => (c.accent3, c.accent),
    };
    a.lerp_to_gamma(b, f)
}

/// Мягкое светящееся пятно: цвет плавно тает к краю.
fn glow(p: &Painter, center: Pos2, r: f32, col: Color32, alpha: u8) {
    let n = 48usize;
    let mut m = egui::Mesh::default();
    let c0 = tint(col, alpha);
    let c1 = tint(col, (alpha as f32 * 0.35) as u8);
    m.colored_vertex(center, c0);
    for ring in 0..2 {
        for i in 0..n {
            let a = (i as f32 / n as f32) * std::f32::consts::TAU;
            let (rad, color) = if ring == 0 {
                (r * 0.5, c1)
            } else {
                (r, Color32::TRANSPARENT)
            };
            m.colored_vertex(
                Pos2::new(center.x + rad * a.cos(), center.y + rad * a.sin()),
                color,
            );
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        m.add_triangle(0, (1 + i) as u32, (1 + j) as u32);
        let (a, b) = ((1 + i) as u32, (1 + j) as u32);
        let (c, d) = ((1 + n + i) as u32, (1 + n + j) as u32);
        m.add_triangle(a, b, c);
        m.add_triangle(b, d, c);
    }
    p.add(egui::Shape::mesh(m));
}

/// Выпуклый многоугольник с плавной сменой цвета по диагонали (слева сверху → справа снизу).
fn grad_fill(p: &Painter, pts: &[Pos2], b: Rect, c0: Color32, c1: Color32) {
    let t_of = |q: Pos2| {
        (((q.x - b.left()) / b.width().max(1.0)) * 0.75
            + ((q.y - b.top()) / b.height().max(1.0)) * 0.25)
            .clamp(0.0, 1.0)
    };
    let mut m = egui::Mesh::default();
    m.colored_vertex(b.center(), c0.lerp_to_gamma(c1, t_of(b.center())));
    for q in pts {
        m.colored_vertex(*q, c0.lerp_to_gamma(c1, t_of(*q)));
    }
    let n = pts.len() as u32;
    for i in 0..n {
        m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    p.add(egui::Shape::mesh(m));
}

fn rrect_points(rect: Rect, r: f32, steps: usize) -> Vec<Pos2> {
    let r = r.min(rect.height() / 2.0).min(rect.width() / 2.0);
    let mut v = Vec::new();
    v.extend(arc_points(
        Pos2::new(rect.right() - r, rect.top() + r),
        r,
        -90.0,
        0.0,
        steps,
    ));
    v.extend(arc_points(
        Pos2::new(rect.right() - r, rect.bottom() - r),
        r,
        0.0,
        90.0,
        steps,
    ));
    v.extend(arc_points(
        Pos2::new(rect.left() + r, rect.bottom() - r),
        r,
        90.0,
        180.0,
        steps,
    ));
    v.extend(arc_points(
        Pos2::new(rect.left() + r, rect.top() + r),
        r,
        180.0,
        270.0,
        steps,
    ));
    v
}

/// Фон окна: тёмная (или светлая) основа и медленно плывущие цветные пятна света.
pub fn backdrop(ctx: &egui::Context, c: &Colors) {
    let p = ctx.layer_painter(egui::LayerId::background());
    let rect = ctx.screen_rect();
    let t = ctx.input(|i| i.time) as f32;
    let (a, b) = if c.dark {
        (
            Color32::from_rgb(0x0C, 0x0D, 0x18),
            Color32::from_rgb(0x08, 0x0C, 0x12),
        )
    } else {
        (
            Color32::from_rgb(0xF7, 0xF8, 0xFD),
            Color32::from_rgb(0xEA, 0xEF, 0xF6),
        )
    };
    let pts = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    grad_fill(&p, &pts, rect, a, b);

    let (w, h) = (rect.width(), rect.height());
    let k: f32 = if c.dark { 1.0 } else { 1.6 };
    let blobs: [(Color32, f32, f32, f32, f32, f32); 3] = [
        (c.accent, 0.85, 0.12, 0.62, 0.0, 62.0),
        (c.accent2, 0.10, 0.92, 0.70, 2.1, 50.0),
        (c.accent3, 0.50, 0.55, 0.50, 4.2, 34.0),
    ];
    for (col, fx, fy, fr, ph, al) in blobs {
        let cx = rect.left() + w * fx + (t * 0.11 + ph).sin() * w * 0.05;
        let cy = rect.top() + h * fy + (t * 0.09 + ph * 1.3).cos() * h * 0.06;
        glow(
            &p,
            Pos2::new(cx, cy),
            w.max(h) * fr,
            col,
            (al * k).min(255.0) as u8,
        );
    }
}

// ------------------------------------------------------------------ шрифты и стиль

/// Берём Segoe UI из самой Windows (он есть везде и выглядит родным).
/// Если файлов нет, остаются шрифты egui по умолчанию.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let windir = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
    let dir = std::path::PathBuf::from(windir).join("Fonts");
    let load = |names: &[&str]| names.iter().find_map(|n| std::fs::read(dir.join(n)).ok());

    let mut prop = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    if let Some(bytes) = load(&["segoeui.ttf"]) {
        fonts
            .font_data
            .insert("unblock-regular".to_owned(), FontData::from_owned(bytes));
        prop.insert(0, "unblock-regular".to_owned());
        fonts
            .families
            .insert(FontFamily::Proportional, prop.clone());
    }
    let mut bold_chain = prop;
    if let Some(bytes) = load(&["seguisb.ttf", "segoeuib.ttf"]) {
        fonts
            .font_data
            .insert("unblock-bold".to_owned(), FontData::from_owned(bytes));
        bold_chain.insert(0, "unblock-bold".to_owned());
    }
    fonts
        .families
        .insert(FontFamily::Name("bold".into()), bold_chain);
    ctx.set_fonts(fonts);
}

fn bold_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn apply(ctx: &egui::Context, c: &Colors) {
    let mut v = if c.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.panel_fill = c.bg;
    v.window_fill = c.solid;
    v.extreme_bg_color = c.bg;
    v.faint_bg_color = c.solid;
    v.window_rounding = egui::Rounding::same(20.0);
    v.menu_rounding = egui::Rounding::same(18.0);
    v.window_stroke = Stroke::new(1.0, c.line);
    v.selection.bg_fill = tint(c.accent, 60);
    v.selection.stroke = Stroke::new(1.0, c.accent_fg);

    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, c.line);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, c.text);
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.rounding = egui::Rounding::same(12.0);
        w.fg_stroke = Stroke::new(1.0, c.text);
    }
    v.widgets.inactive.weak_bg_fill = c.surface2;
    v.widgets.inactive.bg_fill = c.surface2;
    v.widgets.hovered.weak_bg_fill = c.line;
    v.widgets.hovered.bg_fill = c.line;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, c.line);
    v.widgets.active.weak_bg_fill = c.line;
    v.widgets.active.bg_fill = c.line;
    v.widgets.open.weak_bg_fill = c.surface2;
    v.widgets.open.bg_fill = c.surface2;
    ctx.set_visuals(v);

    ctx.style_mut(|s| {
        s.spacing.item_spacing = Vec2::new(10.0, 10.0);
        s.spacing.button_padding = Vec2::new(14.0, 8.0);
        s.text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(15.0));
        s.text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(15.0));
    });
}

// ------------------------------------------------------------------ текст и контейнеры

pub fn bold(text: &str, size: f32, color: Color32) -> RichText {
    RichText::new(text)
        .size(size)
        .color(color)
        .family(FontFamily::Name("bold".into()))
}

pub fn muted(c: &Colors, text: &str) -> RichText {
    RichText::new(text).size(14.0).color(c.muted)
}

/// Карточка: поверхность, тонкий контур, скругление 22.
pub fn card<R>(ui: &mut Ui, c: &Colors, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::none()
        .fill(c.surface)
        .stroke(Stroke::new(1.0, c.line))
        .rounding(28.0)
        .inner_margin(Margin::same(22.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Заголовок страницы.
pub fn header(ui: &mut Ui, c: &Colors, title: &str, subtitle: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(bold(title, 28.0, c.text));
        ui.label(muted(c, subtitle));
    });
}

/// Плашка-«таблетка»: цветной текст на мягкой подложке того же цвета.
pub fn pill(ui: &mut Ui, _c: &Colors, text: &str, color: Color32) {
    Frame::none()
        .fill(tint(color, 34))
        .rounding(50.0)
        .inner_margin(Margin::symmetric(11.0, 4.0))
        .show(ui, |ui| {
            ui.label(bold(text, 12.0, color));
        });
}

/// Тонкая разделительная линия.
pub fn divider(ui: &mut Ui, c: &Colors) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(r, 0.0, c.line);
}

/// Строка настройки: слева название и пояснение, справа произвольный элемент.
pub fn row(ui: &mut Ui, c: &Colors, title: &str, subtitle: &str, add_right: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(50.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(bold(title, 15.0, c.text));
            ui.label(RichText::new(subtitle).size(13.0).color(c.muted));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| add_right(ui));
    });
}

// ------------------------------------------------------------------ кнопки и переключатели

/// Кнопка с плавным наведением. `primary`: акцентная заливка, иначе контурная.
pub fn button(
    ui: &mut Ui,
    c: &Colors,
    text: &str,
    primary: bool,
    enabled: bool,
    width: f32,
    height: f32,
) -> bool {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), sense);
    let id = ui.id().with(("button", text));
    let ctx = ui.ctx().clone();
    let h = ctx.animate_bool_with_time(id, resp.hovered() && enabled, 0.15);

    let (fill, stroke, fg) = if primary {
        if enabled {
            (
                c.accent.lerp_to_gamma(Color32::WHITE, 0.14 * h),
                Stroke::NONE,
                c.on_accent,
            )
        } else {
            (c.surface2, Stroke::NONE, c.muted)
        }
    } else {
        (
            tint(c.text, alpha_f(h, 16.0)),
            Stroke::new(1.0, c.line.lerp_to_gamma(c.muted, 0.6 * h)),
            if enabled { c.text } else { c.muted },
        )
    };
    let p = ui.painter();
    if primary && enabled {
        let pts = rrect_points(rect, 18.0, 8);
        grad_fill(
            p,
            &pts,
            rect,
            c.accent.lerp_to_gamma(Color32::WHITE, 0.14 * h),
            c.accent2.lerp_to_gamma(Color32::WHITE, 0.14 * h),
        );
    } else {
        p.rect_filled(rect, 18.0, fill);
    }
    if stroke != Stroke::NONE {
        p.rect_stroke(rect, 18.0, stroke);
    }
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        bold_font(15.0),
        fg,
    );
    if enabled && resp.hovered() {
        ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
    enabled && resp.clicked()
}

/// Переключатель с плавным движком. Возвращает true в момент нажатия.
pub fn switch(ui: &mut Ui, c: &Colors, id: Id, on: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(48.0, 28.0), Sense::click());
    let ctx = ui.ctx().clone();
    let t = ctx.animate_bool_with_time(id, on, 0.16);
    let p = ui.painter();
    p.rect_filled(rect, 14.0, c.surface2.lerp_to_gamma(c.accent, t));
    p.rect_stroke(
        rect,
        14.0,
        Stroke::new(1.0, c.line.lerp_to_gamma(c.accent, t)),
    );
    let x = rect.left() + 14.0 + t * (rect.width() - 28.0);
    let knob = c.muted.lerp_to_gamma(c.on_accent, t);
    p.circle_filled(Pos2::new(x, rect.center().y), 10.0, knob);
    if resp.hovered() {
        ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// Сегментированный выбор: ползунок плавно переезжает к выбранному варианту.
pub fn segmented(
    ui: &mut Ui,
    c: &Colors,
    id: Id,
    labels: &[&str],
    selected: usize,
    width: f32,
) -> Option<usize> {
    let h = 42.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let ctx = ui.ctx().clone();
    let p = ui.painter().clone();
    p.rect_filled(rect, 15.0, c.surface2);

    let n = labels.len().max(1);
    let seg_w = (rect.width() - 8.0) / n as f32;
    let pos = ctx.animate_value_with_time(id.with("pos"), selected as f32, 0.2);
    let hl = Rect::from_min_size(
        Pos2::new(rect.left() + 4.0 + pos * seg_w, rect.top() + 4.0),
        Vec2::new(seg_w, h - 8.0),
    );
    p.rect_filled(hl, 11.0, tint(c.accent, 38));
    p.rect_stroke(hl, 11.0, Stroke::new(1.0, tint(c.accent, 110)));

    let mut clicked = None;
    for (i, label) in labels.iter().enumerate() {
        let r = Rect::from_min_size(
            Pos2::new(rect.left() + 4.0 + i as f32 * seg_w, rect.top() + 4.0),
            Vec2::new(seg_w, h - 8.0),
        );
        let resp = ui.interact(r, id.with(i), Sense::click());
        let sel_t = (1.0 - (pos - i as f32).abs()).clamp(0.0, 1.0);
        let col = c.muted.lerp_to_gamma(c.accent_fg, sel_t);
        p.text(
            r.center(),
            Align2::CENTER_CENTER,
            *label,
            bold_font(14.0),
            col,
        );
        if resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

/// Ряд цветных кружков для выбора акцента.
pub fn swatches(ui: &mut Ui, c: &Colors, id: Id, selected: usize) -> Option<usize> {
    let ctx = ui.ctx().clone();
    let mut clicked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for (i, (_, [r, g, b])) in ACCENTS.iter().enumerate() {
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
            let t = ctx.animate_bool_with_time(id.with(i), i == selected, 0.15);
            let p = ui.painter();
            p.circle_filled(rect.center(), 10.0, Color32::from_rgb(*r, *g, *b));
            p.circle_stroke(
                rect.center(),
                14.0,
                Stroke::new(2.0, tint(c.text, alpha_f(t, 230.0))),
            );
            if resp.hovered() {
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

/// Что сделали со строкой стратегии.
pub enum RowClick {
    None,
    Select,
    Use,
}

/// Строка списка стратегий: точка выбора, название, результат проверки.
/// У лучшей стратегии справа ещё метка «ЛУЧШАЯ» и кнопка «Использовать?».
pub fn strategy_row(
    ui: &mut Ui,
    c: &Colors,
    id: Id,
    name: &str,
    selected: bool,
    result: Option<(u8, u8)>,
    best: bool,
) -> RowClick {
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::click());
    let ctx = ui.ctx().clone();
    let sel_t = ctx.animate_bool_with_time(id.with("sel"), selected, 0.18);
    let hov_t = ctx.animate_bool_with_time(id.with("hov"), resp.hovered(), 0.12);
    let p = ui.painter().clone();

    p.rect_filled(
        rect,
        14.0,
        tint(c.text, alpha_f(hov_t * (1.0 - sel_t), 12.0)),
    );
    p.rect_filled(rect, 14.0, tint(c.accent, alpha_f(sel_t, 30.0)));

    // Точка выбора.
    let dot = Pos2::new(rect.left() + 24.0, rect.center().y);
    p.circle_stroke(
        dot,
        8.0,
        Stroke::new(
            1.6,
            c.line
                .lerp_to_gamma(c.accent_fg, sel_t)
                .lerp_to_gamma(c.muted, (1.0 - sel_t) * 0.5),
        ),
    );
    if sel_t > 0.0 {
        p.circle_filled(dot, 4.5 * sel_t, c.accent);
    }

    p.text(
        Pos2::new(rect.left() + 46.0, rect.center().y),
        Align2::LEFT_CENTER,
        name,
        bold_font(15.0),
        c.muted
            .lerp_to_gamma(c.text, (sel_t + hov_t * 0.6).min(1.0)),
    );

    // Правая часть собирается справа налево.
    let mut x = rect.right() - 12.0;
    let mut used = false;
    if best && !selected {
        let br = Rect::from_min_size(
            Pos2::new(x - 112.0, rect.top() + 8.0),
            Vec2::new(112.0, 30.0),
        );
        let r2 = ui.interact(br, id.with("use"), Sense::click());
        let h = ctx.animate_bool_with_time(id.with("use_h"), r2.hovered(), 0.15);
        p.rect_filled(br, 12.0, c.accent.lerp_to_gamma(Color32::WHITE, 0.14 * h));
        p.text(
            br.center(),
            Align2::CENTER_CENTER,
            "Использовать?",
            bold_font(13.0),
            c.on_accent,
        );
        if r2.hovered() {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
        used = r2.clicked();
        x -= 120.0;
    }
    if best {
        let pr = Rect::from_min_size(
            Pos2::new(x - 72.0, rect.center().y - 11.0),
            Vec2::new(72.0, 22.0),
        );
        p.rect_filled(pr, 11.0, tint(c.accent, 40));
        p.text(
            pr.center(),
            Align2::CENTER_CENTER,
            "ЛУЧШАЯ",
            bold_font(11.0),
            c.accent_fg,
        );
        x -= 80.0;
    }
    if let Some((ok, total)) = result {
        let col = if ok == 0 {
            c.junk
        } else if ok >= total {
            c.accent_fg
        } else {
            c.warn
        };
        p.text(
            Pos2::new(x, rect.center().y),
            Align2::RIGHT_CENTER,
            format!("{ok}/{total}"),
            bold_font(14.0),
            col,
        );
    }

    if resp.hovered() {
        ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
    if used {
        RowClick::Use
    } else if resp.clicked() {
        RowClick::Select
    } else {
        RowClick::None
    }
}

/// Большая круглая кнопка питания: стеклянный диск, перелив по кольцу и мягкое свечение.
/// `run`: 0 выключено, 1 запускается, 2 работает.
pub fn power_button(ui: &mut Ui, c: &Colors, id: Id, run: u8, enabled: bool) -> bool {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(180.0), sense);
    let ctx = ui.ctx().clone();
    let on_t = ctx.animate_bool_with_time(id.with("on"), run == 2, 0.5);
    let hov_t = ctx.animate_bool_with_time(id.with("hov"), resp.hovered() && enabled, 0.18);
    let time = ctx.input(|i| i.time) as f32;
    let center = rect.center();
    let p = ui.painter();

    // Свечение: при запуске пульсирует жёлтым, при работе горит акцентом.
    let (glow_col, glow_k) = if run == 1 {
        (c.warn, 0.55 + 0.45 * (time * 3.2).sin())
    } else {
        (c.accent, on_t.max(hov_t * 0.25))
    };
    if glow_k > 0.01 {
        glow(p, center, 120.0, glow_col, alpha_f(glow_k, 110.0));
    }

    let body_r = 52.0 + hov_t * 1.5;
    // Стеклянный диск, поверх него (при работе) цветной градиент.
    p.circle_filled(center, body_r, c.surface2);
    if on_t > 0.01 {
        let pts = arc_points(center, body_r, 0.0, 360.0, 64);
        let b = Rect::from_center_size(center, Vec2::splat(body_r * 2.0));
        grad_fill(
            p,
            &pts,
            b,
            tint(c.accent, alpha_f(on_t, 255.0)),
            tint(c.accent2, alpha_f(on_t, 255.0)),
        );
    }

    // Кольцо с переливом; вращается, пока что-то запущено.
    let ring_r = body_r + 10.0;
    let phase = if run == 0 { 0.0 } else { time * 0.12 };
    let n = 96;
    for i in 0..n {
        let a0 = (i as f32 / n as f32) * std::f32::consts::TAU;
        let a1 = ((i + 1) as f32 / n as f32) * std::f32::consts::TAU;
        let live = if run == 1 {
            c.warn
        } else {
            iridescent(c, i as f32 / n as f32 + phase)
        };
        let col = c.line.lerp_to_gamma(live, (on_t + hov_t * 0.35).min(1.0));
        let p0 = Pos2::new(center.x + ring_r * a0.cos(), center.y + ring_r * a0.sin());
        let p1 = Pos2::new(center.x + ring_r * a1.cos(), center.y + ring_r * a1.sin());
        p.line_segment([p0, p1], Stroke::new(3.0, col));
    }

    let icon_col = if run == 1 {
        c.warn
    } else if enabled {
        c.muted
            .lerp_to_gamma(c.on_accent, on_t)
            .lerp_to_gamma(c.text, hov_t * 0.35 * (1.0 - on_t))
    } else {
        tint(c.muted, 120)
    };
    power_icon(p, center, 18.0, 3.2, icon_col);

    if run != 0 {
        ctx.request_repaint();
    }
    if enabled && resp.hovered() {
        ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
    enabled && resp.clicked()
}

/// Пункт боковой колонки: значок и название, плавная подсветка выбранного.
pub fn nav_item(
    ui: &mut Ui,
    c: &Colors,
    id: Id,
    icon: fn(&Painter, Pos2, Color32),
    label: &str,
    selected: bool,
) -> bool {
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::click());
    let ctx = ui.ctx().clone();
    let sel_t = ctx.animate_bool_with_time(id.with("sel"), selected, 0.18);
    let hov_t = ctx.animate_bool_with_time(id.with("hov"), resp.hovered(), 0.12);
    let p = ui.painter();
    p.rect_filled(
        rect,
        14.0,
        tint(c.text, alpha_f(hov_t * (1.0 - sel_t), 12.0)),
    );
    if sel_t > 0.01 {
        let pts = rrect_points(rect, 18.0, 8);
        grad_fill(
            p,
            &pts,
            rect,
            tint(c.accent, alpha_f(sel_t, 58.0)),
            tint(c.accent2, alpha_f(sel_t, 26.0)),
        );
    }
    icon_color(
        c,
        sel_t,
        hov_t,
        icon,
        p,
        Pos2::new(rect.left() + 26.0, rect.center().y),
    );
    let text_col = c
        .muted
        .lerp_to_gamma(c.text, (sel_t + hov_t * 0.5).min(1.0));
    p.text(
        Pos2::new(rect.left() + 50.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        bold_font(15.0),
        text_col,
    );
    if resp.hovered() {
        ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn icon_color(
    c: &Colors,
    sel_t: f32,
    hov_t: f32,
    icon: fn(&Painter, Pos2, Color32),
    p: &Painter,
    at: Pos2,
) {
    let col = c
        .muted
        .lerp_to_gamma(c.accent_fg, (sel_t + hov_t * 0.4).min(1.0));
    icon(p, at, col);
}

// ------------------------------------------------------------------ значки (рисуются линиями)

fn off(c: Pos2, x: f32, y: f32) -> Pos2 {
    Pos2::new(c.x + x, c.y + y)
}

/// Ломаная с круглыми стыками.
fn poly(p: &Painter, pts: &[Pos2], w: f32, col: Color32, closed: bool) {
    let stroke = Stroke::new(w, col);
    for pair in pts.windows(2) {
        p.line_segment([pair[0], pair[1]], stroke);
    }
    if closed && pts.len() > 2 {
        p.line_segment([pts[pts.len() - 1], pts[0]], stroke);
    }
    for q in pts {
        p.circle_filled(*q, w / 2.0, col);
    }
}

fn arc_points(center: Pos2, r: f32, from_deg: f32, to_deg: f32, steps: usize) -> Vec<Pos2> {
    (0..=steps)
        .map(|i| {
            let a = (from_deg + (to_deg - from_deg) * i as f32 / steps as f32).to_radians();
            Pos2::new(center.x + r * a.cos(), center.y + r * a.sin())
        })
        .collect()
}

pub fn icon_shield(p: &Painter, ctr: Pos2, col: Color32) {
    let pts = [
        off(ctr, -8.0, -7.0),
        off(ctr, 0.0, -10.0),
        off(ctr, 8.0, -7.0),
        off(ctr, 8.0, 1.0),
        off(ctr, 0.0, 10.0),
        off(ctr, -8.0, 1.0),
    ];
    poly(p, &pts, 1.8, col, true);
    let check = [
        off(ctr, -3.5, 0.0),
        off(ctr, -0.5, 3.0),
        off(ctr, 4.0, -3.0),
    ];
    poly(p, &check, 1.8, col, false);
}

pub fn icon_plane(p: &Painter, ctr: Pos2, col: Color32) {
    let pts = [
        off(ctr, -10.0, 0.5),
        off(ctr, 10.0, -8.0),
        off(ctr, 4.5, 9.0),
        off(ctr, 0.0, 2.5),
    ];
    poly(p, &pts, 1.8, col, true);
    poly(
        p,
        &[off(ctr, 0.0, 2.5), off(ctr, 10.0, -8.0)],
        1.8,
        col,
        false,
    );
}

pub fn icon_gear(p: &Painter, ctr: Pos2, col: Color32) {
    p.circle_stroke(ctr, 5.0, Stroke::new(1.8, col));
    for k in 0..8 {
        let a = (k as f32 * 45.0).to_radians();
        let (s, c) = a.sin_cos();
        poly(
            p,
            &[off(ctr, c * 7.5, s * 7.5), off(ctr, c * 10.0, s * 10.0)],
            2.2,
            col,
            false,
        );
    }
}

fn power_icon(p: &Painter, ctr: Pos2, r: f32, w: f32, col: Color32) {
    // Дуга с разрывом сверху и вертикальная черта: значок питания.
    let arc = arc_points(ctr, r, -50.0, 230.0, 30);
    poly(p, &arc, w, col, false);
    poly(
        p,
        &[off(ctr, 0.0, -r - 3.0), off(ctr, 0.0, -2.0)],
        w,
        col,
        false,
    );
}

/// Фирменный знак: градиентный квадрат с открытым замком.
pub fn brand_mark(p: &Painter, rect: Rect, c: &Colors) {
    let pts = rrect_points(rect, 12.0, 8);
    grad_fill(p, &pts, rect, c.accent, c.accent2);
    let ctr = rect.center();
    let ink = c.on_accent;
    // Тело замка.
    p.rect_filled(
        Rect::from_center_size(off(ctr, 0.0, 5.5), Vec2::new(19.0, 14.0)),
        4.5,
        ink,
    );
    // Дужка: ровная полуокружность; правая ножка идёт в тело, левая поднята, замок открыт.
    let arc = arc_points(off(ctr, 0.0, -5.0), 6.0, 180.0, 360.0, 14);
    poly(p, &arc, 2.6, ink, false);
    poly(
        p,
        &[off(ctr, 6.0, -5.0), off(ctr, 6.0, -1.0)],
        2.6,
        ink,
        false,
    );
    // Скважина.
    p.circle_filled(off(ctr, 0.0, 5.0), 1.9, c.accent);
}
