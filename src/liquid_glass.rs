use egui::{
    Align2, Color32, Context, FontId, Frame, Id, Margin, Mesh, Pos2, Rect, Response, Rounding,
    Sense, Shape, Stroke, Ui, Vec2,
};

// ---------------------------------------------------------------------------
// 1. Safe Premultiplied Color Helper (works in const & non-const contexts)
// ---------------------------------------------------------------------------
pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    let af = a as u16;
    Color32::from_rgba_premultiplied(
        ((r as u16 * af) / 255) as u8,
        ((g as u16 * af) / 255) as u8,
        ((b as u16 * af) / 255) as u8,
        a,
    )
}

// ---------------------------------------------------------------------------
// 2. Dark & Light Mode Liquid Glass Tokens
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, Debug)]
pub struct GlassTheme {
    pub is_dark: bool,
    pub bg_base: Color32,
    pub orb_a: Color32,
    pub orb_b: Color32,
    pub orb_c: Color32,
    pub glass_fill: Color32,
    pub glass_fill_elevated: Color32,
    pub glass_hover: Color32,
    pub rim_top_left: Color32,
    pub rim_bottom_right: Color32,
    pub shadow_color: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
}

impl GlassTheme {
    /// Tinted smoked glass (Dark Mode)
    pub const DARK: Self = Self {
        is_dark: true,
        bg_base: Color32::from_rgb(8, 10, 14),
        orb_a: rgba(16, 185, 129, 72),
        orb_b: rgba(56, 189, 248, 52),
        orb_c: rgba(99, 102, 241, 44),
        glass_fill: rgba(20, 26, 36, 165),
        glass_fill_elevated: rgba(30, 38, 52, 195),
        glass_hover: rgba(255, 255, 255, 22),
        rim_top_left: rgba(255, 255, 255, 95),
        rim_bottom_right: rgba(255, 255, 255, 12),
        shadow_color: rgba(0, 0, 0, 120),
        accent: Color32::from_rgb(52, 211, 153),
        accent_soft: rgba(52, 211, 153, 42),
        text_primary: Color32::from_rgb(244, 246, 248),
        text_secondary: Color32::from_rgb(156, 163, 175),
        text_muted: Color32::from_rgb(107, 114, 128),
    };

    /// Milky frosted crystal (Light Mode)
    pub const LIGHT: Self = Self {
        is_dark: false,
        bg_base: Color32::from_rgb(236, 240, 246),
        orb_a: rgba(16, 185, 129, 55),
        orb_b: rgba(56, 189, 248, 55),
        orb_c: rgba(167, 139, 250, 45),
        glass_fill: rgba(255, 255, 255, 175),
        glass_fill_elevated: rgba(255, 255, 255, 220),
        glass_hover: rgba(0, 0, 0, 12),
        rim_top_left: rgba(255, 255, 255, 235),
        rim_bottom_right: rgba(15, 23, 42, 24),
        shadow_color: rgba(15, 23, 42, 34),
        accent: Color32::from_rgb(5, 150, 105),
        accent_soft: rgba(5, 150, 105, 32),
        text_primary: Color32::from_rgb(15, 23, 42),
        text_secondary: Color32::from_rgb(71, 85, 105),
        text_muted: Color32::from_rgb(100, 116, 139),
    };

    pub fn apply(&self, ctx: &Context) {
        let mut visuals = if self.is_dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.window_fill = self.bg_base;
        visuals.panel_fill = Color32::TRANSPARENT;
        visuals.extreme_bg_color = self.glass_fill;
        visuals.override_text_color = Some(self.text_primary);
        visuals.widgets.inactive.rounding = Rounding::same(14.0);
        visuals.widgets.inactive.bg_fill = self.glass_fill_elevated;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.rim_bottom_right);
        visuals.widgets.hovered.rounding = Rounding::same(14.0);
        visuals.widgets.active.rounding = Rounding::same(14.0);
        visuals.selection.bg_fill = self.accent_soft;
        visuals.selection.stroke = Stroke::new(1.0, self.accent);
        ctx.set_visuals(visuals);
    }
}

// ---------------------------------------------------------------------------
// 3. Spring Physics (Damped Harmonic Oscillator for 60–120 FPS motion)
// ---------------------------------------------------------------------------
pub fn spring_step(ctx: &Context, id: Id, target: f32, stiffness: f32, damping: f32) -> f32 {
    let dt = ctx.input(|i| i.unstable_dt).clamp(0.001, 0.033);
    let (mut pos, mut vel): (f32, f32) = ctx
        .data(|d| d.get_temp(id))
        .unwrap_or((target, 0.0));

    let force = (target - pos) * stiffness;
    vel = (vel + force * dt) * (-damping * dt).exp();
    pos += vel * dt;

    if (target - pos).abs() > 0.001 || vel.abs() > 0.001 {
        ctx.request_repaint();
    } else {
        pos = target;
        vel = 0.0;
    }

    ctx.data_mut(|d| d.insert_temp(id, (pos, vel)));
    pos
}

// ---------------------------------------------------------------------------
// 4. Dynamic Smooth Mesh Gradient Backdrop (Zero Bullseye Rings)
// ---------------------------------------------------------------------------
pub fn paint_liquid_backdrop(ctx: &Context, rect: Rect, theme: &GlassTheme, time: f64) {
    let painter = ctx.layer_painter(egui::LayerId::background());
    painter.rect_filled(rect, 0.0, theme.bg_base);

    let t = time as f32 * 0.22;
    let dx = t.sin() * 0.08 * rect.width();
    let dy = (t * 0.8).cos() * 0.06 * rect.height();

    let mut mesh = Mesh::default();
    let pts = [
        (Pos2::new(rect.left(), rect.top()), theme.orb_a),
        (Pos2::new(rect.center().x + dx, rect.top()), theme.orb_b),
        (Pos2::new(rect.right(), rect.top()), theme.bg_base),
        (Pos2::new(rect.left(), rect.center().y + dy), theme.bg_base),
        (Pos2::new(rect.center().x - dx, rect.center().y), theme.orb_c),
        (Pos2::new(rect.right(), rect.center().y - dy), theme.orb_b),
        (Pos2::new(rect.left(), rect.bottom()), theme.orb_b),
        (Pos2::new(rect.center().x + dx, rect.bottom()), theme.bg_base),
        (Pos2::new(rect.right(), rect.bottom()), theme.orb_a),
    ];
    for (p, c) in pts {
        mesh.colored_vertex(p, c);
    }
    let tris = [
        (0, 1, 3), (1, 4, 3), (1, 2, 4), (2, 5, 4),
        (3, 4, 6), (4, 7, 6), (4, 5, 7), (5, 8, 7),
    ];
    for (a, b, c) in tris {
        mesh.add_triangle(a, b, c);
    }
    painter.add(Shape::mesh(mesh));
}

// ---------------------------------------------------------------------------
// 5. Specular Rim Light (Bright Top-Left → Fading Bottom-Right)
// ---------------------------------------------------------------------------
fn paint_specular_rim(painter: &egui::Painter, rect: Rect, rounding: f32, theme: &GlassTheme) {
    painter.rect_stroke(rect, rounding, Stroke::new(1.0, theme.rim_bottom_right));
    let inset = rounding.min(rect.width() * 0.25).min(rect.height() * 0.25);
    painter.line_segment(
        [
            Pos2::new(rect.left() + inset, rect.top() + 0.5),
            Pos2::new(rect.right() - inset, rect.top() + 0.5),
        ],
        Stroke::new(1.0, theme.rim_top_left),
    );
    painter.line_segment(
        [
            Pos2::new(rect.left() + 0.5, rect.top() + inset),
            Pos2::new(rect.left() + 0.5, rect.center().y),
        ],
        Stroke::new(1.0, rgba(255, 255, 255, if theme.is_dark { 55 } else { 180 })),
    );
}

// ---------------------------------------------------------------------------
// 6. Reusable Component: GlassCard
// ---------------------------------------------------------------------------
pub fn glass_card<R>(
    ui: &mut Ui,
    theme: &GlassTheme,
    rounding: f32,
    padding: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let inner = Frame::none()
        .fill(theme.glass_fill)
        .rounding(Rounding::same(rounding))
        .inner_margin(Margin::same(padding))
        .shadow(egui::epaint::Shadow {
            offset: Vec2::new(0.0, 10.0),
            blur: 24.0,
            spread: 0.0,
            color: theme.shadow_color,
        })
        .show(ui, add_contents);

    paint_specular_rim(ui.painter(), inner.response.rect, rounding, theme);
    inner.inner
}

// ---------------------------------------------------------------------------
// 7. Reusable Component: GlassButton (with 0.96x spring press)
// ---------------------------------------------------------------------------
pub fn glass_button(
    ui: &mut Ui,
    theme: &GlassTheme,
    label: &str,
    primary: bool,
    size: Vec2,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let target_scale = if response.is_pointer_down_being_used() {
        0.96
    } else {
        1.0
    };
    let scale = spring_step(ui.ctx(), response.id.with("scale"), target_scale, 420.0, 26.0);
    let draw_rect = Rect::from_center_size(rect.center(), rect.size() * scale);
    let radius = draw_rect.height() * 0.5;

    let fill = if primary {
        theme.accent_soft
    } else if response.hovered() {
        theme.glass_hover
    } else {
        theme.glass_fill_elevated
    };

    let painter = ui.painter();
    painter.rect_filled(draw_rect, radius, fill);
    paint_specular_rim(painter, draw_rect, radius, theme);

    let text_color = if primary {
        theme.accent
    } else {
        theme.text_primary
    };
    painter.text(
        draw_rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(14.5),
        text_color,
    );
    response
}

// ---------------------------------------------------------------------------
// 8. Reusable Component: GlassNavBar (Floating Pill with Gliding Indicator)
// ---------------------------------------------------------------------------
pub fn glass_nav_bar(
    ui: &mut Ui,
    theme: &GlassTheme,
    tabs: &[&str],
    active_index: &mut usize,
) {
    let count = tabs.len().max(1);
    let bar_h = 56.0;
    let total_w = ui.available_width().min(420.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total_w, bar_h), Sense::hover());
    let radius = bar_h * 0.5;
    let painter = ui.painter();

    painter.add(Shape::rect_filled(
        rect.translate(Vec2::new(0.0, 8.0)),
        radius,
        theme.shadow_color,
    ));
    painter.rect_filled(rect, radius, theme.glass_fill_elevated);
    paint_specular_rim(painter, rect, radius, theme);

    let tab_w = (rect.width() - 8.0) / count as f32;
    let spring_idx = spring_step(
        ui.ctx(),
        ui.id().with("nav_pill"),
        *active_index as f32,
        300.0,
        28.0,
    );
    let pill_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 4.0 + spring_idx * tab_w, rect.top() + 4.0),
        Vec2::new(tab_w, bar_h - 8.0),
    );
    painter.rect_filled(pill_rect, (bar_h - 8.0) * 0.5, theme.accent_soft);
    paint_specular_rim(painter, pill_rect, (bar_h - 8.0) * 0.5, theme);

    for (i, label) in tabs.iter().enumerate() {
        let tab_rect = Rect::from_min_size(
            Pos2::new(rect.left() + 4.0 + i as f32 * tab_w, rect.top() + 4.0),
            Vec2::new(tab_w, bar_h - 8.0),
        );
        let resp = ui.interact(tab_rect, ui.id().with(("tab", i)), Sense::click());
        if resp.clicked() {
            *active_index = i;
        }
        let color = if *active_index == i {
            theme.accent
        } else {
            theme.text_secondary
        };
        painter.text(
            tab_rect.center(),
            Align2::CENTER_CENTER,
            *label,
            FontId::proportional(13.0),
            color,
        );
    }
}

// ---------------------------------------------------------------------------
// 9. Reusable Component: GlassSheet (Expandable Spring Bottom Sheet)
// ---------------------------------------------------------------------------
pub fn glass_sheet<R>(
    ctx: &Context,
    theme: &GlassTheme,
    open: &mut bool,
    screen_rect: Rect,
    bottom_safe_area: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) {
    let t = spring_step(
        ctx,
        Id::new("glass_sheet_open"),
        if *open { 1.0 } else { 0.0 },
        240.0,
        24.0,
    );
    if t <= 0.01 {
        return;
    }

    let sheet_h = 340.0;
    let y = screen_rect.bottom() - (sheet_h + bottom_safe_area) * t;
    let rect = Rect::from_min_size(
        Pos2::new(screen_rect.left() + 12.0, y),
        Vec2::new(screen_rect.width() - 24.0, sheet_h),
    );

    egui::Area::new(Id::new("liquid_glass_sheet"))
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            glass_card(ui, theme, 28.0, 18.0, |ui| {
                let (handle_rect, resp) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 16.0),
                    Sense::click_and_drag(),
                );
                if resp.clicked() || (resp.drag_delta().y > 12.0) {
                    *open = false;
                }
                let pill = Rect::from_center_size(handle_rect.center(), Vec2::new(40.0, 4.0));
                ui.painter().rect_filled(pill, 2.0, theme.text_muted);
                ui.add_space(6.0);
                add_contents(ui);
            });
        });
}
