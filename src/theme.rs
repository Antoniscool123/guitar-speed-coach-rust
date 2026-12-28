use egui::{Color32, Context, FontId, Frame, Margin, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

/// Rent, moderne mørkt design med korrekt premultiplied alpha i konstanter
pub struct GlassPalette;

impl GlassPalette {
    pub const BG_DEEP: Color32 = Color32::from_rgb(10, 12, 16);
    pub const GLASS_FILL: Color32 = Color32::from_rgb(20, 24, 32);
    pub const GLASS_FILL_SOFT: Color32 = Color32::from_rgba_premultiplied(12, 12, 12, 12);
    pub const GLASS_BORDER: Color32 = Color32::from_rgba_premultiplied(26, 26, 26, 26);
    pub const GLASS_BORDER_BRIGHT: Color32 = Color32::from_rgba_premultiplied(58, 58, 58, 58);
    pub const ACCENT_GREEN: Color32 = Color32::from_rgb(52, 211, 153);
    pub const ACCENT_GREEN_SOFT: Color32 = Color32::from_rgba_premultiplied(8, 31, 23, 38);
    pub const ACCENT_CYAN: Color32 = Color32::from_rgb(56, 189, 248);
    pub const ACCENT_YELLOW: Color32 = Color32::from_rgb(250, 204, 21);
    pub const ACCENT_RED: Color32 = Color32::from_rgb(248, 113, 113);
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(243, 244, 246);
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(156, 163, 175);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(107, 114, 128);
}

pub fn apply_glass_theme(ctx: &Context) {
    let mut visuals = egui::Visuals::dark();
    visuals

cd ~/guitar-speed-coach-rust

cat << 'EOF' > src/theme.rs
use egui::{Color32, Context, FontId, Frame, Margin, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

/// Rent, moderne mørkt design med korrekt premultiplied alpha i konstanter
pub struct GlassPalette;

impl GlassPalette {
    pub const BG_DEEP: Color32 = Color32::from_rgb(10, 12, 16);
    pub const GLASS_FILL: Color32 = Color32::from_rgb(20, 24, 32);
    pub const GLASS_FILL_SOFT: Color32 = Color32::from_rgba_premultiplied(12, 12, 12, 12);
    pub const GLASS_BORDER: Color32 = Color32::from_rgba_premultiplied(26, 26, 26, 26);
    pub const GLASS_BORDER_BRIGHT: Color32 = Color32::from_rgba_premultiplied(58, 58, 58, 58);
    pub const ACCENT_GREEN: Color32 = Color32::from_rgb(52, 211, 153);
    pub const ACCENT_GREEN_SOFT: Color32 = Color32::from_rgba_premultiplied(8, 31, 23, 38);
    pub const ACCENT_CYAN: Color32 = Color32::from_rgb(56, 189, 248);
    pub const ACCENT_YELLOW: Color32 = Color32::from_rgb(250, 204, 21);
    pub const ACCENT_RED: Color32 = Color32::from_rgb(248, 113, 113);
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(243, 244, 246);
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(156, 163, 175);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(107, 114, 128);
}

pub fn apply_glass_theme(ctx: &Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = GlassPalette::BG_DEEP;
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.faint_bg_color = GlassPalette::GLASS_FILL_SOFT;
    visuals.extreme_bg_color = Color32::from_rgb(14, 17, 23);
    visuals.override_text_color = Some(GlassPalette::TEXT_PRIMARY);

    let rounding = Rounding::same(12.0);
    visuals.widgets.noninteractive.rounding = rounding;
    visuals.widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, GlassPalette::GLASS_BORDER);

    visuals.widgets.inactive.rounding = Rounding::same(12.0);
    visuals.widgets.inactive.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 16);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, GlassPalette::GLASS_BORDER);

    visuals.widgets.hovered.rounding = Rounding::same(12.0);
    visuals.widgets.hovered.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 28);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, GlassPalette::GLASS_BORDER_BRIGHT);

    visuals.widgets.active.rounding = Rounding::same(12.0);
    visuals.widgets.active.bg_fill = GlassPalette::ACCENT_GREEN_SOFT;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, GlassPalette::ACCENT_GREEN);

    visuals.selection.bg_fill = GlassPalette::ACCENT_GREEN_SOFT;
    visuals.selection.stroke = Stroke::new(1.0, GlassPalette::ACCENT_GREEN);

    ctx.set_visuals(visuals);
}

/// Ren, mørk baggrund uden skarpe bullseye-cirkler
pub fn paint_ambient_background(ctx: &Context, rect: Rect, _time: f64) {
    let painter = ctx.layer_painter(egui::LayerId::background());
    painter.rect_filled(rect, 0.0, GlassPalette::BG_DEEP);

    // Helt diskret, mørkt emerald skær i toppen
    let orb1_center = Pos2::new(rect.right() * 0.85, rect.top() + 100.0);
    painter.circle_filled(
        orb1_center,
        220.0,
        Color32::from_rgba_unmultiplied(52, 211, 153, 14),
    );
}

/// Rent mørkt kort med diskret 1px kant
pub fn glass_card<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::none()
        .fill(GlassPalette::GLASS_FILL)
        .stroke(Stroke::new(1.0, GlassPalette::GLASS_BORDER))
        .rounding(Rounding::same(18.0))
        .inner_margin(Margin::same(16.0))
        .show(ui, add_contents)
        .inner
}

/// Animeret iOS-style pill toggle switch (Speed Burst)
pub fn animated_toggle(ui: &mut Ui, on: &mut bool) -> egui::Response {
    let desired_size = Vec2::new(48.0, 28.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }

    let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
    let bg_color = if *on {
        GlassPalette::ACCENT_GREEN
    } else {
        Color32::from_rgb(45, 52, 64)
    };

    let painter = ui.painter();
    let radius = 0.5 * rect.height();
    painter.rect_filled(rect, radius, bg_color);
    painter.rect_stroke(rect, radius, Stroke::new(1.0, GlassPalette::GLASS_BORDER));

    let circle_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
    let center = Pos2::new(circle_x, rect.center().y);
    painter.circle_filled(center, radius - 3.5, Color32::WHITE);

    response
}

/// Rund play/stop knap med god kontrast
pub fn animated_play_button(ui: &mut Ui, is_playing: bool, beat_pulse: f32) -> egui::Response {
    let size = Vec2::splat(62.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    let center = rect.center();

    if is_playing {
        let glow_r = 30.0 + beat_pulse * 8.0;
        let alpha = (40.0 * (1.0 - beat_pulse * 0.5)).max(8.0) as u8;
        painter.circle_filled(
            center,
            glow_r,
            Color32::from_rgba_unmultiplied(52, 211, 153, alpha),
        );
    }

    let bg = if is_playing {
        GlassPalette::ACCENT_GREEN_SOFT
    } else if response.hovered() {
        Color32::from_rgb(42, 50, 64)
    } else {
        Color32::from_rgb(30, 36, 46)
    };
    painter.circle_filled(center, 28.0, bg);
    painter.circle_stroke(
        center,
        28.0,
        Stroke::new(
            1.5,
            if is_playing {
                GlassPalette::ACCENT_GREEN
            } else {
                GlassPalette::GLASS_BORDER_BRIGHT
            },
        ),
    );

    if is_playing {
        let sq = Rect::from_center_size(center, Vec2::splat(16.0));
        painter.rect_filled(sq, 4.0, GlassPalette::ACCENT_GREEN);
    } else {
        let p1 = center + Vec2::new(-5.0, -9.0);
        let p2 = center + Vec2::new(9.0, 0.0);
        let p3 = center + Vec2::new(-5.0, 9.0);
        painter.add(egui::Shape::convex_polygon(
            vec![p1, p2, p3],
            GlassPalette::TEXT_PRIMARY,
            Stroke::NONE,
        ));
    }

    response
}

/// Lille pill-badge (f.eks. "AI COACH" eller "IN TUNE")
pub fn pill_badge(ui: &mut Ui, text: &str, text_color: Color32, fill: Color32, border: Color32) {
    Frame::none()
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .rounding(Rounding::same(99.0))
        .inner_margin(Margin::symmetric(10.0, 4.0))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text)
                    .font(FontId::proportional(11.0))
                    .strong()
                    .color(text_color),
            );
        });
}
