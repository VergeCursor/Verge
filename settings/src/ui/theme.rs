use eframe::egui::{self, Color32, FontId, TextStyle};

pub const RADIUS: u8 = 11;
pub struct Palette {
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub line: Color32,
}
pub fn palette(ui: &egui::Ui) -> Palette {
    neutral(ui.visuals().dark_mode)
}
fn neutral(dark: bool) -> Palette {
    if dark {
        Palette {
            text: Color32::from_gray(248),
            muted: Color32::from_gray(185),
            accent: Color32::from_gray(255),
            line: Color32::from_white_alpha(39),
        }
    } else {
        Palette {
            text: Color32::from_gray(15),
            muted: Color32::from_gray(78),
            accent: Color32::from_gray(0),
            line: Color32::from_black_alpha(41),
        }
    }
}
pub fn asset(name: &str) -> std::path::PathBuf {
    std::env::current_exe()
        .unwrap_or_default()
        .with_file_name(name)
}
pub fn apply_theme(context: &egui::Context, light: bool) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, file) in [("reader", "Shippori-Reader.ttf"), ("logo", "Flaviotte.ttf")] {
        let Ok(data) = std::fs::read(asset("fonts").join(file)) else {
            continue;
        };
        fonts.font_data.insert(
            name.into(),
            std::sync::Arc::new(egui::FontData::from_owned(data)),
        );
        if name == "reader" {
            fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .insert(0, name.into());
        }
    }
    let mut logo = fonts.families[&egui::FontFamily::Proportional].clone();
    if fonts.font_data.contains_key("logo") {
        logo.insert(0, "logo".into());
    }
    fonts
        .families
        .insert(egui::FontFamily::Name("logo".into()), logo);
    context.set_fonts(fonts);
    context.set_theme(if light {
        egui::Theme::Light
    } else {
        egui::Theme::Dark
    });
    context.all_styles_mut(|style| {
        style.animation_time = 0.14;
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(14.));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(13.));
        style
            .text_styles
            .insert(TextStyle::Heading, FontId::proportional(20.));
        style.spacing.item_spacing = egui::vec2(8., 6.);
        let v = &mut style.visuals;
        let p = neutral(v.dark_mode);
        v.hyperlink_color = p.text;
        v.selection.bg_fill = p.accent.gamma_multiply(0.22);
        v.selection.stroke.color = p.accent;
        v.warn_fg_color = p.text;
        v.error_fg_color = p.text;
    });
}

#[test]
fn both_palettes_are_neutral() {
    for dark in [true, false] {
        let p = neutral(dark);
        for c in [p.text, p.muted, p.accent, p.line] {
            assert_eq!([c.r(), c.g()], [c.b(); 2]);
        }
        assert_eq!(p.accent, if dark { Color32::WHITE } else { Color32::BLACK });
    }
}
