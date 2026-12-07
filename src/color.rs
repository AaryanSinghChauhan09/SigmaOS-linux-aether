//! Color model — RGB hex parsing and palette generation.

/// An RGB color (0-255 per channel).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
}

impl Color {
    /// New color.
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Parse `#RRGGBB` or `RRGGBB`.
    pub fn parse(hex: &str) -> Result<Self, crate::AetherError> {
        let h = hex.trim().trim_start_matches('#');
        if h.len() != 6 {
            return Err(crate::AetherError::InvalidColor(hex.to_string()));
        }
        let r = u8::from_str_radix(&h[0..2], 16)
            .map_err(|_| crate::AetherError::InvalidColor(hex.to_string()))?;
        let g = u8::from_str_radix(&h[2..4], 16)
            .map_err(|_| crate::AetherError::InvalidColor(hex.to_string()))?;
        let b = u8::from_str_radix(&h[4..6], 16)
            .map_err(|_| crate::AetherError::InvalidColor(hex.to_string()))?;
        Ok(Self { r, g, b })
    }

    /// To `#RRGGBB` string.
    pub fn hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// HSL lightness 0.0-1.0 (for generating variants).
    pub fn lightness(&self) -> f64 {
        let max = self.r.max(self.g).max(self.b) as f64 / 255.0;
        let min = self.r.min(self.g).min(self.b) as f64 / 255.0;
        (max + min) / 2.0
    }

    /// Mix two colors (t=0 → a, t=1 → b).
    pub fn mix(a: Self, b: Self, t: f64) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            r: (a.r as f64 + (b.r as f64 - a.r as f64) * t) as u8,
            g: (a.g as f64 + (b.g as f64 - a.g as f64) * t) as u8,
            b: (a.b as f64 + (b.b as f64 - a.b as f64) * t) as u8,
        }
    }

    /// Darken/lighten by factor (0.5 = half brightness).
    pub fn shade(&self, factor: f64) -> Self {
        Self {
            r: (self.r as f64 * factor).min(255.0) as u8,
            g: (self.g as f64 * factor).min(255.0) as u8,
            b: (self.b as f64 * factor).min(255.0) as u8,
        }
    }
}

/// `#RRGGBB` → Color.
pub fn hex_to_rgb(hex: &str) -> Result<Color, crate::AetherError> {
    Color::parse(hex)
}

/// Color → `#RRGGBB`.
pub fn rgb_to_hex(c: Color) -> String {
    c.hex()
}

/// A theme palette: wallpaper accent + derived bg/fg.
#[derive(Debug, Clone)]
pub struct Palette {
    /// Accent color (from wallpaper).
    pub accent: Color,
    /// Background (darkened accent or neutral dark).
    pub bg: Color,
    /// Foreground (lightened accent or near-white).
    pub fg: Color,
    /// Surface (slightly lighter bg).
    pub surface: Color,
    /// Error/danger color.
    pub danger: Color,
    /// Success color.
    pub success: Color,
}

impl Palette {
    /// Generate a palette from a wallpaper accent color.
    pub fn from_accent(accent: Color) -> Self {
        let l = accent.lightness();
        // Dark theme if accent is light, light theme if dark.
        let dark = l < 0.6;
        Self {
            accent,
            bg: if dark {
                accent.shade(0.12)
            } else {
                Color::new(250, 250, 250)
            },
            fg: if dark {
                Color::new(245, 245, 245)
            } else {
                Color::new(30, 30, 30)
            },
            surface: if dark {
                accent.shade(0.2)
            } else {
                Color::new(230, 230, 230)
            },
            danger: Color::new(220, 60, 60),
            success: Color::new(60, 180, 90),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hex() {
        let c = Color::parse("#ff8800").unwrap();
        assert_eq!(c.r, 255);
        assert_eq!(c.g, 136);
        assert_eq!(c.b, 0);
        assert_eq!(c.hex(), "#ff8800");
    }

    #[test]
    fn test_mix_and_shade() {
        let a = Color::new(0, 0, 0);
        let b = Color::new(255, 255, 255);
        let m = Color::mix(a, b, 0.5);
        assert_eq!(m.r, 127);
        let s = a.shade(0.5);
        assert_eq!(s.r, 0);
    }

    #[test]
    fn test_palette_from_accent() {
        let p = Palette::from_accent(Color::new(30, 100, 200));
        assert_eq!(p.accent.b, 200);
        assert!(p.bg.r < 100); // dark theme
    }
}
