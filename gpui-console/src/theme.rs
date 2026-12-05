use gpui::{rgba, Hsla, Rgba};

/// Authentic GitHub Light (Primer Light) palette matching the approved V4 preview.
pub const CANVAS: u32 = 0xFFFFFF;
pub const SUBTLE_BG: u32 = 0xF6F8FA;
pub const HOVER_BG: u32 = 0xEFF2F5;
pub const NAV_ACTIVE_BG: u32 = 0xE6EBEF;
pub const BORDER: u32 = 0xD0D7DE;
pub const BORDER_MUTED: u32 = 0xE5E9EE;
pub const TEXT: u32 = 0x1F2328;
pub const TEXT_2: u32 = 0x424A53;
pub const MUTED: u32 = 0x656D76;
pub const SUBTLE_TEXT: u32 = 0x8C959F;
pub const ACCENT: u32 = 0x0969DA;
pub const ACCENT_DARK: u32 = 0x0550AE;
pub const GREEN: u32 = 0x1F883D;
pub const GREEN_HOVER: u32 = 0x1A7F37;
pub const SWITCH_OFF: u32 = 0xEAEEF2;
pub const SWITCH_KNOB_BORDER: u32 = 0xB6C0CA;
pub const TRACK_BG: u32 = 0xE1E6EC;
pub const WHITE: u32 = 0xFFFFFF;

pub const RAIL_WIDTH: f32 = 164.0;
pub const TOPBAR_HEIGHT: f32 = 48.0;
pub const DOCK_HEIGHT: f32 = 50.0;
pub const RADIUS_CARD: f32 = 6.0;
pub const RADIUS_INNER: f32 = 4.0;

pub fn hex(rgb: u32) -> Hsla {
    rgba((rgb << 8) | 0xFF).into()
}

pub fn hex_alpha(rgb: u32, alpha: f32) -> Hsla {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
    rgba((rgb << 8) | a).into()
}

pub fn parse_hex_color(input: &str) -> Option<u32> {
    let s = input.trim().trim_start_matches('#');
    if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(s, 16).ok()
}

pub fn normalize_hex_color(input: &str) -> Option<String> {
    let v = parse_hex_color(input)?;
    Some(format!("#{:06X}", v))
}

pub fn rgb_from_hex(input: &str, fallback: u32) -> Rgba {
    let v = parse_hex_color(input).unwrap_or(fallback);
    rgba((v << 8) | 0xFF)
}
