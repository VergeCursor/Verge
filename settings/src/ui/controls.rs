//! Shared settings controls. Keep interaction and painting together here.
//! The caller owns preference state and persistence.
use super::theme::palette;
use eframe::egui::{self, *};

pub(crate) fn text(ui: &Ui, x: f32, y: f32, label: &str, n: f32, color: Color32) {
    ui.painter().text(
        pos2(x, y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(n),
        color,
    );
}
pub(crate) enum SliderScale {
    Speed,
    Volume,
}

pub(crate) fn slider(
    ui: &Ui,
    x: f32,
    r: f32,
    y: f32,
    label: &str,
    scale: SliderScale,
    v: &mut f64,
) {
    let colors = palette(ui);
    let volume = matches!(scale, SliderScale::Volume);
    text(ui, x, y, label, 14., colors.text);
    let rail = (x + 145.)..=(r - 63.);
    let area = Rect::from_min_max(
        pos2(*rail.start() - 6., y - 15.),
        pos2(*rail.end() + 6., y + 15.),
    );
    let a = ui
        .interact(area, ui.scope_id().with(label), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::PointingHand);
    if a.double_clicked() {
        *v = 1.
    } else if let Some(p) = a.interact_pointer_pos() {
        *v = if volume {
            egui::remap_clamp(p.x, rail.clone(), 0.0..=100.).round() as f64 / 100.
        } else {
            (egui::remap_clamp(p.x, rail.clone(), 1.0..=30.).round() as f64) / 10.
        };
    }
    let xx = egui::remap_clamp(
        *v as f32,
        if volume { 0.0..=1. } else { 0.1..=3. },
        rail.clone(),
    );
    let hot = a.hovered() || a.dragged();
    ui.painter().hline(rail.clone(), y, (1., colors.line));
    ui.painter()
        .hline(*rail.start()..=xx, y, (1., colors.muted));
    ui.painter().circle_filled(
        pos2(xx, y),
        if hot { 4. } else { 3. },
        if hot { colors.text } else { colors.muted },
    );
    let display = if volume {
        format!("{:.0}%", *v * 100.)
    } else {
        format!("{:.1}×", v)
    };
    text(ui, r - 48., y, &display, 13., colors.accent);
}

pub(crate) fn toggle(
    ui: &Ui,
    x: f32,
    r: f32,
    y: f32,
    label: &str,
    value: &mut bool,
    available: bool,
) {
    let c = palette(ui);
    let enabled = available || *value;
    let area = Rect::from_min_max(pos2(x, y - 15.), pos2(r, y + 15.));
    let response = ui
        .interact(area, ui.scope_id().with(label), Sense::click())
        .on_hover_cursor(if enabled {
            CursorIcon::PointingHand
        } else {
            CursorIcon::NotAllowed
        });
    if response.clicked() && enabled {
        *value = !*value;
    }
    text(ui, x, y, label, 14., if enabled { c.text } else { c.muted });
    let progress = ui.ctx().animate_bool(response.id, *value);
    ui.painter().rect_filled(
        Rect::from_center_size(pos2(r - 19., y), vec2(38., 21.)),
        11.,
        if *value { c.accent } else { c.line },
    );
    ui.painter().circle_filled(
        pos2(r - 27. + 16. * progress, y),
        7.5,
        if *value {
            if ui.visuals().dark_mode {
                Color32::BLACK
            } else {
                Color32::WHITE
            }
        } else {
            c.muted
        },
    );
}
