use eframe::egui::{self, Color32, Margin, Rounding, Stroke};
use qrcode::{Color as QrColor, QrCode};
use std::{env, fs, path::PathBuf};

#[derive(Debug, Clone, Copy)]
pub struct ObsidianTheme {
    pub bg: Color32,
    pub sidebar: Color32,
    pub card: Color32,
    pub card_alt: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub secondary: Color32,
    pub cyan: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub danger: Color32,
}

fn parse_hex_color(hex: &str) -> Option<Color32> {
    let h = hex.trim().strip_prefix('#')?;
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

impl ObsidianTheme {
    pub fn load_from_maca_os() -> Self {
        let mut accent = Color32::from_rgb(0x7a, 0xa2, 0xf7);
        let mut secondary = Color32::from_rgb(0xbb, 0x9a, 0xf7);
        let mut cyan = Color32::from_rgb(0x7d, 0xcf, 0xff);

        if let Ok(home) = env::var("HOME") {
            let p = PathBuf::from(home).join(".config/maca/settings_state.json");
            if let Ok(txt) = fs::read_to_string(p) {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
                    let mut custom_found = false;
                    for key in ["custom_accent", "accent_color", "accent_hex"] {
                        if let Some(c) = v.get(key).and_then(|x| x.as_str()).and_then(parse_hex_color) {
                            accent = c;
                            cyan = c;
                            custom_found = true;
                            break;
                        }
                    }
                    if !custom_found {
                        match v.get("accent_palette").and_then(|x| x.as_str()).unwrap_or("") {
                            "cyan" | "ocean" => {
                                accent = Color32::from_rgb(0x38, 0xbd, 0xf8);
                                secondary = Color32::from_rgb(0x81, 0x8c, 0xf8);
                                cyan = Color32::from_rgb(0x7d, 0xd3, 0xfc);
                            }
                            "purple" | "violet" => {
                                accent = Color32::from_rgb(0xa7, 0x8b, 0xfa);
                                secondary = Color32::from_rgb(0xf4, 0x72, 0xb6);
                                cyan = Color32::from_rgb(0xc4, 0xb5, 0xfd);
                            }
                            "emerald" | "green" => {
                                accent = Color32::from_rgb(0x34, 0xd3, 0x99);
                                secondary = Color32::from_rgb(0x38, 0xbd, 0xf8);
                                cyan = Color32::from_rgb(0x6e, 0xe7, 0xb7);
                            }
                            "rose" | "red" => {
                                accent = Color32::from_rgb(0xfb, 0x71, 0x85);
                                secondary = Color32::from_rgb(0xc0, 0x84, 0xfc);
                                cyan = Color32::from_rgb(0xfd, 0xa4, 0xaf);
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        Self {
            bg: Color32::from_rgb(8, 11, 22),
            sidebar: Color32::from_rgb(12, 16, 31),
            card: Color32::from_rgb(18, 24, 44),
            card_alt: Color32::from_rgb(24, 33, 59),
            border: Color32::from_rgba_unmultiplied(150, 195, 255, 36),
            text: Color32::from_rgb(241, 245, 255),
            muted: Color32::from_rgb(142, 156, 194),
            accent,
            secondary,
            cyan,
            ok: Color32::from_rgb(158, 206, 106),
            warn: Color32::from_rgb(224, 175, 104),
            danger: Color32::from_rgb(247, 118, 142),
        }
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(14.0, 9.0);

        let mut vis = egui::Visuals::dark();
        vis.override_text_color = Some(self.text);
        vis.panel_fill = self.bg;
        vis.window_fill = self.card;
        vis.extreme_bg_color = Color32::from_rgb(6, 9, 18);
        vis.selection.bg_fill = Color32::from_rgba_unmultiplied(
            self.accent.r(),
            self.accent.g(),
            self.accent.b(),
            75,
        );
        vis.widgets.noninteractive.bg_fill = self.card;
        vis.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.border);
        vis.widgets.noninteractive.rounding = Rounding::same(14.0);

        vis.widgets.inactive.bg_fill = self.card_alt;
        vis.widgets.inactive.bg_stroke = Stroke::new(1.0, self.border);
        vis.widgets.inactive.rounding = Rounding::same(12.0);

        vis.widgets.hovered.bg_fill = Color32::from_rgb(33, 45, 80);
        vis.widgets.hovered.bg_stroke = Stroke::new(1.0, self.cyan);
        vis.widgets.hovered.rounding = Rounding::same(12.0);

        vis.widgets.active.bg_fill = self.accent;
        vis.widgets.active.fg_stroke = Stroke::new(1.5, Color32::from_rgb(7, 10, 20));
        vis.widgets.active.rounding = Rounding::same(12.0);

        style.visuals = vis;
        ctx.set_style(style);
    }

    pub fn card_frame(&self) -> egui::Frame {
        egui::Frame::none()
            .fill(self.card)
            .rounding(Rounding::same(18.0))
            .stroke(Stroke::new(1.0, self.border))
            .inner_margin(Margin::symmetric(18.0, 16.0))
    }
}

pub fn build_qr_matrix(data: &str) -> Option<(usize, Vec<bool>)> {
    let code = QrCode::new(data.as_bytes()).ok()?;
    let width = code.width();
    let bits = code
        .to_colors()
        .into_iter()
        .map(|c| matches!(c, QrColor::Dark))
        .collect();
    Some((width, bits))
}

pub fn build_app_icon() -> egui::IconData {
    let size = 64u32;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 / (size - 1) as f32;
            let fy = y as f32 / (size - 1) as f32;
            let in_m = (x >= 13 && x <= 20 && y >= 15 && y <= 49)
                || (x >= 44 && x <= 51 && y >= 15 && y <= 49)
                || ((y as i32 - 15) >= (x as i32 - 17) - 3
                    && (y as i32 - 15) <= (x as i32 - 17) + 4
                    && x >= 17
                    && x <= 32
                    && y >= 15
                    && y <= 38)
                || ((y as i32 - 15) >= (47 - x as i32) - 3
                    && (y as i32 - 15) <= (47 - x as i32) + 4
                    && x >= 32
                    && x <= 47
                    && y >= 15
                    && y <= 38);

            if in_m {
                let r = (125.0 + fx * 62.0) as u8;
                let g = (207.0 - fy * 53.0) as u8;
                let b = (255.0 - fx * 8.0) as u8;
                rgba.extend_from_slice(&[r, g, b, 255]);
            } else {
                let edge = x < 3 || x > 60 || y < 3 || y > 60;
                if edge {
                    rgba.extend_from_slice(&[122, 162, 247, 175]);
                } else {
                    rgba.extend_from_slice(&[9, 13, 26, 255]);
                }
            }
        }
    }
    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_qr_matrix_and_parses_hex() {
        let (w, bits) = build_qr_matrix("http://192.168.1.27:47291/?pair=abc").unwrap();
        assert!(w >= 21);
        assert_eq!(bits.len(), w * w);
        assert_eq!(parse_hex_color("#7aa2f7"), Some(Color32::from_rgb(0x7a, 0xa2, 0xf7)));
        assert_eq!(parse_hex_color("invalid"), None);
    }
}
