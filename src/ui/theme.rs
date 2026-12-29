use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Rect, Stroke, StrokeKind, Vec2};

// Official Classic Retro MIDAS WinIDE Color Palette
pub const BG_WIN98: Color32 = Color32::from_rgb(0xD4, 0xD0, 0xC8);
pub const BG_PANEL: Color32 = Color32::from_rgb(0xEC, 0xE9, 0xD8);
pub const BEVEL_LIGHT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const BEVEL_SOFT: Color32 = Color32::from_rgb(0xDF, 0xDF, 0xDF);
pub const BEVEL_DARK: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);
pub const BEVEL_DEEP: Color32 = Color32::from_rgb(0x40, 0x40, 0x40);

pub const MIDAS_NAVY: Color32 = Color32::from_rgb(0x0A, 0x24, 0x6A);
pub const MIDAS_BLUE: Color32 = Color32::from_rgb(0x3A, 0x6E, 0xA5);
pub const MIDAS_TEAL: Color32 = Color32::from_rgb(0x00, 0x80, 0x80);

pub const PCB_GREEN: Color32 = Color32::from_rgb(0x18, 0x5A, 0x37);
pub const PCB_DARK: Color32 = Color32::from_rgb(0x0F, 0x3D, 0x24);
pub const PCB_TRACE: Color32 = Color32::from_rgb(0x28, 0x7D, 0x4D);
pub const SILKSCREEN: Color32 = Color32::from_rgb(0xE8, 0xF5, 0xEA);
pub const IC_BLACK: Color32 = Color32::from_rgb(0x1C, 0x1E, 0x22);
pub const PIN_SILVER: Color32 = Color32::from_rgb(0xC8, 0xCC, 0xD0);

pub const LCD_BG: Color32 = Color32::from_rgb(0xAD, 0xCE, 0x45);
pub const LCD_CELL_BG: Color32 = Color32::from_rgb(0x9A, 0xBC, 0x38);
pub const LCD_INK: Color32 = Color32::from_rgb(0x12, 0x24, 0x06);

pub const TERM_BG: Color32 = Color32::from_rgb(0x0C, 0x14, 0x10);
pub const TERM_FG: Color32 = Color32::from_rgb(0x33, 0xFF, 0x66);

pub const LED_RED_ON: Color32 = Color32::from_rgb(0xFF, 0x2B, 0x2B);
pub const LED_RED_OFF: Color32 = Color32::from_rgb(0x42, 0x16, 0x16);
pub const LED_GREEN_ON: Color32 = Color32::from_rgb(0x28, 0xFF, 0x66);
pub const TUTOR_AMBER: Color32 = Color32::from_rgb(0xFF, 0xB8, 0x00);

pub const CODE_BG: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const TEXT_DARK: Color32 = Color32::from_rgb(0x10, 0x10, 0x10);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x55, 0x55, 0x55);
pub const DIFF_FLASH: Color32 = Color32::from_rgb(0xB8, 0x00, 0x00);

pub fn apply_retro_winide_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::light();
    style.visuals.window_fill = BG_WIN98;
    style.visuals.panel_fill = BG_WIN98;
    style.visuals.faint_bg_color = BG_PANEL;
    style.visuals.extreme_bg_color = CODE_BG;
    style.visuals.code_bg_color = CODE_BG;
    style.visuals.selection.bg_fill = MIDAS_NAVY;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);

    style.visuals.widgets.noninteractive.bg_fill = BG_WIN98;
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_DARK);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BEVEL_DARK);
    style.visuals.widgets.noninteractive.corner_radius = CornerRadius::ZERO;

    style.visuals.widgets.inactive.bg_fill = BG_PANEL;
    style.visuals.widgets.inactive.weak_bg_fill = BG_WIN98;
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_DARK);
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BEVEL_DARK);
    style.visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;

    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(0xE2, 0xDF, 0xD5);
    style.visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0xE2, 0xDF, 0xD5);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, MIDAS_NAVY);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, MIDAS_NAVY);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;

    style.visuals.widgets.active.bg_fill = Color32::from_rgb(0xC0, 0xBC, 0xB0);
    style.visuals.widgets.active.weak_bg_fill = Color32::from_rgb(0xC0, 0xBC, 0xB0);
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT_DARK);
    style.visuals.widgets.active.corner_radius = CornerRadius::ZERO;

    style.visuals.window_corner_radius = CornerRadius::ZERO;
    style.visuals.menu_corner_radius = CornerRadius::ZERO;
    style.spacing.item_spacing = Vec2::new(5.0, 4.0);
    style.spacing.button_padding = Vec2::new(7.0, 3.0);
    style.spacing.window_margin = Margin::same(4);

    let mut scroll = egui::style::ScrollStyle::solid();
    scroll.bar_width = 12.0;
    scroll.handle_min_length = 24.0;
    scroll.bar_inner_margin = 3.0;
    scroll.bar_outer_margin = 1.0;
    style.spacing.scroll = scroll;

    ctx.set_style(style);
}

/// Draw classic Windows 98 / XP 3D raised or sunken bevel border around a rect.
pub fn draw_bevel(painter: &egui::Painter, rect: Rect, raised: bool) {
    let tl_outer = if raised { BEVEL_LIGHT } else { BEVEL_DEEP };
    let tl_inner = if raised { BEVEL_SOFT } else { BEVEL_DARK };
    let br_outer = if raised { BEVEL_DEEP } else { BEVEL_LIGHT };
    let br_inner = if raised { BEVEL_DARK } else { BEVEL_SOFT };

    let l = rect.left();
    let r = rect.right();
    let t = rect.top();
    let b = rect.bottom();

    painter.line_segment([egui::pos2(l, t), egui::pos2(r, t)], Stroke::new(1.0_f32, tl_outer));
    painter.line_segment([egui::pos2(l, t), egui::pos2(l, b)], Stroke::new(1.0_f32, tl_outer));
    painter.line_segment([egui::pos2(l + 1.0, t + 1.0), egui::pos2(r - 1.0, t + 1.0)], Stroke::new(1.0_f32, tl_inner));
    painter.line_segment([egui::pos2(l + 1.0, t + 1.0), egui::pos2(l + 1.0, b - 1.0)], Stroke::new(1.0_f32, tl_inner));

    painter.line_segment([egui::pos2(l, b), egui::pos2(r, b)], Stroke::new(1.0_f32, br_outer));
    painter.line_segment([egui::pos2(r, t), egui::pos2(r, b)], Stroke::new(1.0_f32, br_outer));
    painter.line_segment([egui::pos2(l + 1.0, b - 1.0), egui::pos2(r - 1.0, b - 1.0)], Stroke::new(1.0_f32, br_inner));
    painter.line_segment([egui::pos2(r - 1.0, t + 1.0), egui::pos2(r - 1.0, b - 1.0)], Stroke::new(1.0_f32, br_inner));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetroIcon {
    Load,
    Run,
    Pause,
    Step,
    Reset,
    Open,
    Save,
    Export,
    Copy,
    AutoWire,
    Tutor,
    SpeakerOn,
    SpeakerOff,
    Book,
    Pdf,
    Homework,
}

pub fn retro_button(ui: &mut egui::Ui, text: &str, selected: bool) -> egui::Response {
    let fill = if selected { MIDAS_NAVY } else { BG_WIN98 };
    let fg = if selected { Color32::WHITE } else { TEXT_DARK };
    let btn = egui::Button::new(egui::RichText::new(text).color(fg).strong())
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, if selected { MIDAS_NAVY } else { BEVEL_DARK }))
        .corner_radius(CornerRadius::ZERO);
    let resp = ui.add(btn);
    draw_bevel(ui.painter(), resp.rect, !selected && !resp.is_pointer_button_down_on());
    resp
}

pub fn retro_icon_button(
    ui: &mut egui::Ui,
    icon: RetroIcon,
    text: &str,
    selected: bool,
) -> egui::Response {
    let fg = if selected { Color32::WHITE } else { TEXT_DARK };
    let font = FontId::proportional(12.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let icon_sz = 13.0_f32;
    let gap = 5.0_f32;
    let pad_x = 7.0_f32;
    let pad_y = 3.5_f32;
    let size = Vec2::new(
        pad_x * 2.0 + icon_sz + gap + galley.size().x,
        (galley.size().y + pad_y * 2.0).max(22.0),
    );
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let down = resp.is_pointer_button_down_on();
    let fill = if selected {
        MIDAS_NAVY
    } else if down {
        Color32::from_rgb(0xC0, 0xBC, 0xB0)
    } else if resp.hovered() {
        Color32::from_rgb(0xE2, 0xDF, 0xD5)
    } else {
        BG_WIN98
    };

    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::ZERO, fill);
    draw_bevel(p, rect, !selected && !down);

    let shift = if down { Vec2::splat(1.0) } else { Vec2::ZERO };
    let icon_rect = Rect::from_min_size(
        egui::pos2(rect.left() + pad_x, rect.center().y - icon_sz * 0.5) + shift,
        Vec2::splat(icon_sz),
    );
    draw_retro_icon(p, icon_rect, icon, selected);

    let text_pos = egui::pos2(
        rect.left() + pad_x + icon_sz + gap,
        rect.center().y - galley.size().y * 0.5,
    ) + shift;
    p.galley(text_pos, galley, fg);
    resp
}

pub fn retro_chip_tab(
    ui: &mut egui::Ui,
    title: &str,
    subtitle: &str,
    active: bool,
) -> egui::Response {
    let title_col = if active { Color32::WHITE } else { TEXT_DARK };
    let sub_col = if active {
        Color32::from_rgb(0xC8, 0xDF, 0xFF)
    } else {
        TEXT_MUTED
    };

    let t_galley = ui
        .painter()
        .layout_no_wrap(title.to_string(), FontId::proportional(12.5), title_col);
    let s_galley = ui
        .painter()
        .layout_no_wrap(subtitle.to_string(), FontId::monospace(9.5), sub_col);

    let text_w = t_galley.size().x.max(s_galley.size().x);
    let chip_w = 24.0_f32;
    let pad_x = 10.0_f32;
    let gap = 9.0_f32;
    let led_zone = 16.0_f32;
    let total_w = (pad_x * 2.0 + chip_w + gap + text_w + led_zone).max(236.0);
    let total_h = 36.0_f32;

    let (rect, resp) = ui.allocate_exact_size(Vec2::new(total_w, total_h), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hovered = resp.hovered();

    let fill = if active {
        MIDAS_NAVY
    } else if hovered {
        Color32::from_rgb(0xF6, 0xF1, 0xDC)
    } else {
        BG_PANEL
    };

    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::ZERO, fill);

    if active {
        // Bold 3px amber top accent stripe + crisp highlight border
        let stripe = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 3.5));
        p.rect_filled(stripe, CornerRadius::ZERO, TUTOR_AMBER);
        p.rect_stroke(
            rect,
            CornerRadius::ZERO,
            Stroke::new(1.5_f32, Color32::from_rgb(0x04, 0x12, 0x3A)),
            StrokeKind::Inside,
        );
    } else {
        draw_bevel(p, rect, !resp.is_pointer_button_down_on());
        if hovered {
            p.rect_stroke(
                rect,
                CornerRadius::ZERO,
                Stroke::new(1.0_f32, MIDAS_NAVY),
                StrokeKind::Inside,
            );
        }
    }

    // Vector DIP IC chip icon on left
    let ic_rect = Rect::from_min_size(
        egui::pos2(rect.left() + pad_x, rect.center().y - 9.0),
        Vec2::new(chip_w, 18.0),
    );
    let pin_col = if active { Color32::from_rgb(0xE8, 0xEA, 0xF0) } else { BEVEL_DARK };
    for i in 0..4 {
        let px = ic_rect.left() + 3.0 + (i as f32) * 5.2;
        p.line_segment(
            [egui::pos2(px, ic_rect.top() - 3.0), egui::pos2(px, ic_rect.bottom() + 3.0)],
            Stroke::new(1.5_f32, pin_col),
        );
    }
    p.rect_filled(ic_rect, 1.0, IC_BLACK);
    p.rect_stroke(ic_rect, 1.0, Stroke::new(1.0_f32, pin_col), StrokeKind::Inside);
    p.circle_filled(
        egui::pos2(ic_rect.left() + 4.0, ic_rect.center().y),
        1.5,
        if active { TUTOR_AMBER } else { PIN_SILVER },
    );

    // Title & subtitle
    let tx = rect.left() + pad_x + chip_w + gap;
    let ty = rect.top() + 5.5;
    p.galley(egui::pos2(tx, ty), t_galley, title_col);
    p.galley(egui::pos2(tx, ty + 14.5), s_galley, sub_col);

    // Active status LED on the right edge
    let led_pos = egui::pos2(rect.right() - 10.0, rect.center().y);
    draw_led_circle(p, led_pos, 4.5, active, LED_GREEN_ON);

    resp
}

fn draw_retro_icon(painter: &egui::Painter, r: Rect, icon: RetroIcon, selected: bool) {
    let c = r.center();
    let w = r.width();
    let h = r.height();
    let inv = selected;

    match icon {
        RetroIcon::Run => {
            let col = if inv { Color32::from_rgb(0x88, 0xFF, 0x88) } else { Color32::from_rgb(0x0E, 0x8A, 0x24) };
            let pts = vec![
                egui::pos2(r.left() + w * 0.22, r.top() + h * 0.14),
                egui::pos2(r.left() + w * 0.86, c.y),
                egui::pos2(r.left() + w * 0.22, r.bottom() - h * 0.14),
            ];
            painter.add(egui::Shape::convex_polygon(pts, col, Stroke::new(1.0_f32, Color32::from_rgb(0x08, 0x45, 0x12))));
        }
        RetroIcon::Pause => {
            let col = if inv { Color32::WHITE } else { Color32::from_rgb(0xB8, 0x5C, 0x00) };
            let b1 = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.20, r.top() + h * 0.16),
                egui::pos2(r.left() + w * 0.42, r.bottom() - h * 0.16),
            );
            let b2 = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.58, r.top() + h * 0.16),
                egui::pos2(r.left() + w * 0.80, r.bottom() - h * 0.16),
            );
            painter.rect_filled(b1, 0.0, col);
            painter.rect_filled(b2, 0.0, col);
        }
        RetroIcon::Step => {
            let col = if inv { Color32::WHITE } else { Color32::from_rgb(0x0A, 0x4F, 0xA8) };
            let pts = vec![
                egui::pos2(r.left() + w * 0.14, r.top() + h * 0.20),
                egui::pos2(r.left() + w * 0.62, c.y),
                egui::pos2(r.left() + w * 0.14, r.bottom() - h * 0.20),
            ];
            painter.add(egui::Shape::convex_polygon(pts, col, Stroke::NONE));
            let bar = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.68, r.top() + h * 0.16),
                egui::pos2(r.left() + w * 0.86, r.bottom() - h * 0.16),
            );
            painter.rect_filled(bar, 0.0, col);
        }
        RetroIcon::Reset => {
            let col = if inv { Color32::WHITE } else { Color32::from_rgb(0xB8, 0x1D, 0x1D) };
            let rad = w * 0.34;
            let mut arc_pts = Vec::new();
            for i in 0..=14 {
                let ang = std::f32::consts::PI * 0.25 + (i as f32 / 14.0) * std::f32::consts::PI * 1.45;
                arc_pts.push(c + Vec2::new(ang.cos(), ang.sin()) * rad);
            }
            painter.add(egui::Shape::line(arc_pts, Stroke::new(1.8_f32, col)));
            // Arrowhead at top-left/left
            let tip = c + Vec2::new(-rad * 0.85, -rad * 0.25);
            let arrow = vec![
                tip,
                tip + Vec2::new(-3.0, -3.5),
                tip + Vec2::new(3.5, -2.5),
            ];
            painter.add(egui::Shape::convex_polygon(arrow, col, Stroke::NONE));
        }
        RetroIcon::Load => {
            let col = if inv { Color32::WHITE } else { MIDAS_NAVY };
            // Arrow down into tray (Assemble & Load)
            painter.line_segment(
                [egui::pos2(c.x, r.top() + h * 0.14), egui::pos2(c.x, r.top() + h * 0.62)],
                Stroke::new(2.0_f32, col),
            );
            let head = vec![
                egui::pos2(c.x - 3.5, r.top() + h * 0.44),
                egui::pos2(c.x + 3.5, r.top() + h * 0.44),
                egui::pos2(c.x, r.top() + h * 0.72),
            ];
            painter.add(egui::Shape::convex_polygon(head, col, Stroke::NONE));
            let tray = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.14, r.bottom() - h * 0.24),
                egui::pos2(r.right() - w * 0.14, r.bottom() - h * 0.10),
            );
            painter.rect_filled(tray, 0.0, col);
        }
        RetroIcon::Open => {
            let col = Color32::from_rgb(0xE8, 0xB8, 0x28);
            let edge = Color32::from_rgb(0x7A, 0x58, 0x00);
            let tab = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.10, r.top() + h * 0.20),
                egui::pos2(r.left() + w * 0.50, r.top() + h * 0.36),
            );
            let body = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.10, r.top() + h * 0.32),
                egui::pos2(r.right() - w * 0.10, r.bottom() - h * 0.14),
            );
            painter.rect_filled(tab, 0.0, col);
            painter.rect_filled(body, 0.0, col);
            painter.rect_stroke(body, 0.0, Stroke::new(1.0_f32, edge), StrokeKind::Inside);
        }
        RetroIcon::Save => {
            let col = if inv { Color32::from_rgb(0x8A, 0xC4, 0xFF) } else { Color32::from_rgb(0x1E, 0x55, 0xA8) };
            let body = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.14, r.top() + h * 0.14),
                egui::pos2(r.right() - w * 0.14, r.bottom() - h * 0.14),
            );
            painter.rect_filled(body, 0.0, col);
            let label = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.28, r.top() + h * 0.16),
                egui::pos2(r.right() - w * 0.28, r.top() + h * 0.44),
            );
            painter.rect_filled(label, 0.0, Color32::WHITE);
        }
        RetroIcon::Export => {
            let col = if inv { Color32::WHITE } else { Color32::from_rgb(0x00, 0x6A, 0x6A) };
            let box_r = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.14, r.top() + h * 0.26),
                egui::pos2(r.left() + w * 0.62, r.bottom() - h * 0.18),
            );
            painter.rect_stroke(box_r, 0.0, Stroke::new(1.4_f32, col), StrokeKind::Inside);
            painter.line_segment([c, egui::pos2(r.right() - w * 0.14, c.y)], Stroke::new(1.8_f32, col));
            let arr = vec![
                egui::pos2(r.right() - w * 0.30, c.y - 3.2),
                egui::pos2(r.right() - w * 0.08, c.y),
                egui::pos2(r.right() - w * 0.30, c.y + 3.2),
            ];
            painter.add(egui::Shape::convex_polygon(arr, col, Stroke::NONE));
        }
        RetroIcon::AutoWire => {
            let col = Color32::from_rgb(0xE0, 0x90, 0x00);
            let pts = vec![
                egui::pos2(c.x + 1.0, r.top() + h * 0.10),
                egui::pos2(c.x - 3.5, c.y + 0.5),
                egui::pos2(c.x + 0.5, c.y + 0.5),
                egui::pos2(c.x - 1.0, r.bottom() - h * 0.10),
                egui::pos2(c.x + 3.5, c.y - 0.5),
                egui::pos2(c.x - 0.5, c.y - 0.5),
            ];
            painter.add(egui::Shape::line(pts, Stroke::new(1.6_f32, col)));
        }
        RetroIcon::Tutor => {
            let col = if inv { Color32::WHITE } else { MIDAS_NAVY };
            let pts = vec![
                egui::pos2(c.x, r.top() + h * 0.16),
                egui::pos2(r.right() - w * 0.08, c.y - 1.0),
                egui::pos2(c.x, r.top() + h * 0.62),
                egui::pos2(r.left() + w * 0.08, c.y - 1.0),
            ];
            painter.add(egui::Shape::convex_polygon(pts, col, Stroke::NONE));
            let base = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.28, r.top() + h * 0.58),
                egui::pos2(r.right() - w * 0.28, r.bottom() - h * 0.18),
            );
            painter.rect_filled(base, 0.0, col);
        }
        RetroIcon::SpeakerOn | RetroIcon::SpeakerOff => {
            let col = if inv { Color32::WHITE } else { TEXT_DARK };
            let box_r = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.14, c.y - 2.5),
                egui::pos2(r.left() + w * 0.34, c.y + 2.5),
            );
            painter.rect_filled(box_r, 0.0, col);
            let cone = vec![
                egui::pos2(r.left() + w * 0.32, c.y - 2.5),
                egui::pos2(r.left() + w * 0.58, r.top() + h * 0.16),
                egui::pos2(r.left() + w * 0.58, r.bottom() - h * 0.16),
                egui::pos2(r.left() + w * 0.32, c.y + 2.5),
            ];
            painter.add(egui::Shape::convex_polygon(cone, col, Stroke::NONE));
            if matches!(icon, RetroIcon::SpeakerOn) {
                painter.line_segment(
                    [egui::pos2(r.left() + w * 0.72, c.y - 3.0), egui::pos2(r.left() + w * 0.72, c.y + 3.0)],
                    Stroke::new(1.5_f32, if inv { Color32::from_rgb(0x88, 0xFF, 0x88) } else { Color32::from_rgb(0x0E, 0x8A, 0x24) }),
                );
                painter.line_segment(
                    [egui::pos2(r.left() + w * 0.86, c.y - 4.5), egui::pos2(r.left() + w * 0.86, c.y + 4.5)],
                    Stroke::new(1.5_f32, if inv { Color32::from_rgb(0x88, 0xFF, 0x88) } else { Color32::from_rgb(0x0E, 0x8A, 0x24) }),
                );
            } else {
                painter.line_segment(
                    [egui::pos2(r.left() + w * 0.68, c.y - 3.5), egui::pos2(r.left() + w * 0.90, c.y + 3.5)],
                    Stroke::new(1.6_f32, LED_RED_ON),
                );
                painter.line_segment(
                    [egui::pos2(r.left() + w * 0.90, c.y - 3.5), egui::pos2(r.left() + w * 0.68, c.y + 3.5)],
                    Stroke::new(1.6_f32, LED_RED_ON),
                );
            }
        }
        RetroIcon::Copy => {
            let fg = if inv { Color32::WHITE } else { MIDAS_NAVY };
            let page_fill = if inv { MIDAS_BLUE } else { BG_PANEL };
            let back = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.14, r.top() + h * 0.10),
                egui::pos2(r.right() - w * 0.30, r.bottom() - h * 0.28),
            );
            let front = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.32, r.top() + h * 0.28),
                egui::pos2(r.right() - w * 0.12, r.bottom() - h * 0.10),
            );
            painter.rect_filled(back, 0.0, page_fill);
            painter.rect_stroke(back, 0.0, Stroke::new(1.2_f32, fg), StrokeKind::Inside);
            painter.rect_filled(front, 0.0, page_fill);
            painter.rect_stroke(front, 0.0, Stroke::new(1.2_f32, fg), StrokeKind::Inside);
            painter.line_segment(
                [
                    egui::pos2(front.left() + 2.0, front.center().y - 1.5),
                    egui::pos2(front.right() - 2.0, front.center().y - 1.5),
                ],
                Stroke::new(1.0_f32, fg),
            );
            painter.line_segment(
                [
                    egui::pos2(front.left() + 2.0, front.center().y + 1.5),
                    egui::pos2(front.right() - 2.0, front.center().y + 1.5),
                ],
                Stroke::new(1.0_f32, fg),
            );
        }
        RetroIcon::Book => {
            let fg = if inv { Color32::WHITE } else { MIDAS_NAVY };
            let page = if inv { MIDAS_BLUE } else { Color32::from_rgb(0xFF, 0xFB, 0xE6) };
            let left_p = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.08, r.top() + h * 0.16),
                egui::pos2(c.x, r.bottom() - h * 0.14),
            );
            let right_p = Rect::from_min_max(
                egui::pos2(c.x, r.top() + h * 0.16),
                egui::pos2(r.right() - w * 0.08, r.bottom() - h * 0.14),
            );
            painter.rect_filled(left_p, 0.0, page);
            painter.rect_filled(right_p, 0.0, page);
            painter.rect_stroke(left_p, 0.0, Stroke::new(1.2_f32, fg), StrokeKind::Inside);
            painter.rect_stroke(right_p, 0.0, Stroke::new(1.2_f32, fg), StrokeKind::Inside);
        }
        RetroIcon::Pdf => {
            let col = if inv { Color32::from_rgb(0xFF, 0x99, 0x99) } else { Color32::from_rgb(0xB8, 0x1D, 0x1D) };
            let doc = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.16, r.top() + h * 0.10),
                egui::pos2(r.right() - w * 0.16, r.bottom() - h * 0.10),
            );
            painter.rect_filled(doc, 0.0, Color32::WHITE);
            painter.rect_stroke(doc, 0.0, Stroke::new(1.2_f32, col), StrokeKind::Inside);
            let band = Rect::from_min_max(
                egui::pos2(doc.left(), doc.center().y - 1.5),
                egui::pos2(doc.right(), doc.bottom() - 2.0),
            );
            painter.rect_filled(band, 0.0, col);
        }
        RetroIcon::Homework => {
            let fg = if inv { Color32::from_rgb(0x88, 0xFF, 0x88) } else { Color32::from_rgb(0x0E, 0x7A, 0x24) };
            let box_r = Rect::from_min_max(
                egui::pos2(r.left() + w * 0.14, r.top() + h * 0.14),
                egui::pos2(r.right() - w * 0.14, r.bottom() - h * 0.14),
            );
            painter.rect_stroke(box_r, 0.0, Stroke::new(1.2_f32, if inv { Color32::WHITE } else { MIDAS_NAVY }), StrokeKind::Inside);
            let check = vec![
                egui::pos2(r.left() + w * 0.28, c.y + 0.5),
                egui::pos2(c.x - 0.5, r.bottom() - h * 0.28),
                egui::pos2(r.right() - w * 0.24, r.top() + h * 0.28),
            ];
            painter.add(egui::Shape::line(check, Stroke::new(1.8_f32, fg)));
        }
    }
}

pub fn retro_panel_box(
    ui: &mut egui::Ui,
    title: &str,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let frame = egui::Frame::new()
        .fill(BG_PANEL)
        .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
        .inner_margin(Margin::same(6));
    let outer = frame.show(ui, |ui| {
        // Classic navy bar strip for subwindows
        let hdr_rect = ui.allocate_space(Vec2::new(ui.available_width(), 19.0)).1;
        let hp = ui.painter().with_clip_rect(hdr_rect);
        hp.rect_filled(hdr_rect, 0.0, MIDAS_NAVY);
        hp.text(
            hdr_rect.left_center() + Vec2::new(6.0, 0.0),
            egui::Align2::LEFT_CENTER,
            title,
            FontId::proportional(11.5),
            Color32::WHITE,
        );
        ui.add_space(4.0);
        add_contents(ui);
    });
    draw_bevel(ui.painter(), outer.response.rect, true);
}

/// Classic Win98 draggable vertical splitter (between left/right columns).
/// Returns horizontal drag delta in logical pixels.
pub fn retro_v_splitter(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    width: f32,
    height: f32,
) -> f32 {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let resp = ui
        .interact(rect, ui.id().with(id_salt), egui::Sense::drag())
        .on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
    let active = resp.hovered() || resp.dragged();
    let p = ui.painter();
    let fill = if resp.dragged() {
        Color32::from_rgb(0xB8, 0xB4, 0xA8)
    } else if resp.hovered() {
        Color32::from_rgb(0xC8, 0xC4, 0xBA)
    } else {
        BG_WIN98
    };
    p.rect_filled(rect, CornerRadius::ZERO, fill);
    let cx = rect.center().x;
    p.line_segment(
        [egui::pos2(cx - 1.0, rect.top() + 4.0), egui::pos2(cx - 1.0, rect.bottom() - 4.0)],
        Stroke::new(1.0_f32, BEVEL_LIGHT),
    );
    p.line_segment(
        [egui::pos2(cx + 1.0, rect.top() + 4.0), egui::pos2(cx + 1.0, rect.bottom() - 4.0)],
        Stroke::new(1.0_f32, if active { MIDAS_NAVY } else { BEVEL_DARK }),
    );
    // Center grip dots
    let cy = rect.center().y;
    for offset in [-12.0_f32, -6.0, 0.0, 6.0, 12.0] {
        p.circle_filled(
            egui::pos2(cx, cy + offset),
            1.3,
            if active { MIDAS_NAVY } else { BEVEL_DEEP },
        );
    }
    if resp.dragged() {
        resp.drag_delta().x
    } else {
        0.0
    }
}

/// Classic Win98 draggable horizontal splitter (between top/bottom stacked panes).
/// Returns vertical drag delta in logical pixels.
pub fn retro_h_splitter(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    width: f32,
    height: f32,
) -> f32 {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let resp = ui
        .interact(rect, ui.id().with(id_salt), egui::Sense::drag())
        .on_hover_cursor(egui::CursorIcon::ResizeVertical);
    let active = resp.hovered() || resp.dragged();
    let p = ui.painter();
    let fill = if resp.dragged() {
        Color32::from_rgb(0xB8, 0xB4, 0xA8)
    } else if resp.hovered() {
        Color32::from_rgb(0xC8, 0xC4, 0xBA)
    } else {
        BG_WIN98
    };
    p.rect_filled(rect, CornerRadius::ZERO, fill);
    let cy = rect.center().y;
    p.line_segment(
        [egui::pos2(rect.left() + 4.0, cy - 1.0), egui::pos2(rect.right() - 4.0, cy - 1.0)],
        Stroke::new(1.0_f32, BEVEL_LIGHT),
    );
    p.line_segment(
        [egui::pos2(rect.left() + 4.0, cy + 1.0), egui::pos2(rect.right() - 4.0, cy + 1.0)],
        Stroke::new(1.0_f32, if active { MIDAS_NAVY } else { BEVEL_DARK }),
    );
    let cx = rect.center().x;
    for offset in [-12.0_f32, -6.0, 0.0, 6.0, 12.0] {
        p.circle_filled(
            egui::pos2(cx + offset, cy),
            1.3,
            if active { MIDAS_NAVY } else { BEVEL_DEEP },
        );
    }
    if resp.dragged() {
        resp.drag_delta().y
    } else {
        0.0
    }
}

pub fn draw_led_circle(painter: &egui::Painter, center: egui::Pos2, radius: f32, on: bool, color_on: Color32) {
    if on {
        painter.circle_filled(center, radius + 3.0, color_on.linear_multiply(0.32));
        painter.circle_filled(center, radius, color_on);
        painter.circle_filled(
            center + Vec2::new(-radius * 0.25, -radius * 0.25),
            radius * 0.28,
            Color32::from_rgba_unmultiplied(255, 255, 255, 190),
        );
    } else {
        painter.circle_filled(center, radius, LED_RED_OFF);
    }
    painter.circle_stroke(center, radius, Stroke::new(1.0_f32, Color32::from_rgb(0x20, 0x20, 0x20)));
}

pub fn draw_tutor_pulse(painter: &egui::Painter, rect: Rect, time_sec: f64) {
    let pulse = ((time_sec * 6.0).sin() * 0.5 + 0.5) as f32;
    let expand = 2.0 + pulse * 3.0;
    let color = Color32::from_rgba_unmultiplied(
        TUTOR_AMBER.r(),
        TUTOR_AMBER.g(),
        TUTOR_AMBER.b(),
        (170.0 + pulse * 85.0) as u8,
    );
    painter.rect_stroke(
        rect.expand(expand),
        2.0,
        Stroke::new(2.5_f32, color),
        StrokeKind::Outside,
    );
}

/// Render an authentic Common-Anode 7-Segment Digit inside `rect`.
pub fn draw_seven_seg_digit(
    painter: &egui::Painter,
    rect: Rect,
    ca_byte: u8,
    lit_color: Color32,
    dim_color: Color32,
) {
    let w = rect.width();
    let _h = rect.height();
    let pad = (w * 0.14).max(3.0);
    let thick = (w * 0.14).clamp(3.0, 8.0);
    let x0 = rect.left() + pad;
    let x1 = rect.right() - pad - thick * 0.6;
    let y0 = rect.top() + pad;
    let ym = rect.center().y;
    let y1 = rect.bottom() - pad;

    let seg_col = |bit: u8| -> Color32 {
        if ((ca_byte >> bit) & 1) == 0 {
            lit_color
        } else {
            dim_color
        }
    };

    // a (top)
    painter.line_segment([egui::pos2(x0 + thick * 0.5, y0), egui::pos2(x1 - thick * 0.5, y0)], Stroke::new(thick, seg_col(0)));
    // b (top-right)
    painter.line_segment([egui::pos2(x1, y0 + thick * 0.5), egui::pos2(x1, ym - thick * 0.5)], Stroke::new(thick, seg_col(1)));
    // c (bottom-right)
    painter.line_segment([egui::pos2(x1, ym + thick * 0.5), egui::pos2(x1, y1 - thick * 0.5)], Stroke::new(thick, seg_col(2)));
    // d (bottom)
    painter.line_segment([egui::pos2(x0 + thick * 0.5, y1), egui::pos2(x1 - thick * 0.5, y1)], Stroke::new(thick, seg_col(3)));
    // e (bottom-left)
    painter.line_segment([egui::pos2(x0, ym + thick * 0.5), egui::pos2(x0, y1 - thick * 0.5)], Stroke::new(thick, seg_col(4)));
    // f (top-left)
    painter.line_segment([egui::pos2(x0, y0 + thick * 0.5), egui::pos2(x0, ym - thick * 0.5)], Stroke::new(thick, seg_col(5)));
    // g (middle)
    painter.line_segment([egui::pos2(x0 + thick * 0.5, ym), egui::pos2(x1 - thick * 0.5, ym)], Stroke::new(thick, seg_col(6)));
    // dp (dot)
    let dp_pos = egui::pos2(rect.right() - pad * 0.55, y1);
    painter.circle_filled(dp_pos, thick * 0.55, seg_col(7));
}
