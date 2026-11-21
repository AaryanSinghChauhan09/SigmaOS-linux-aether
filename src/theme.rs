//! Theme model + config generation (Hyprland/Waybar/terminal).

use crate::color::{Color, Palette};

/// A complete theme definition.
#[derive(Debug, Clone)]
pub struct Theme {
    /// Theme name.
    pub name: String,
    /// Palette.
    pub palette: Palette,
    /// Wallpaper path (optional).
    pub wallpaper: Option<String>,
    /// Font family.
    pub font: String,
    /// Terminal font size.
    pub font_size: u32,
}

/// A set of themes.
#[derive(Debug, Default)]
pub struct ThemeSet {
    /// Themes by name.
    pub themes: Vec<Theme>,
}

impl ThemeSet {
    /// Add a theme.
    pub fn add(&mut self, theme: Theme) {
        self.themes.push(theme);
    }
    /// Get theme by name.
    pub fn get(&self, name: &str) -> Option<&Theme> {
        self.themes.iter().find(|t| t.name == name)
    }
}

/// Render Hyprland config fragment for a theme.
pub fn render_hyprland(theme: &Theme) -> String {
    let p = &theme.palette;
    format!(
        "# Hyprland theme: {}\n\
         general {{\n  col.active_border = rgba({a})\n  col.inactive_border = rgba({s})\n}}\n\
         decoration{{\n  rounding = 8\n}}\n\
         environment {{\n  QT_QPA_PLATFORMTHEME = qt5ct\n}}\n",
        theme.name,
        a = rgba(p.accent),
        s = rgba(p.surface),
    )
}

/// Render Waybar CSS for a theme.
pub fn render_waybar(theme: &Theme) -> String {
    let p = &theme.palette;
    format!(
        "/* Waybar theme: {} */\n\
         window#waybar {{\n  background: {};\n}}\n\
         window#waybar label {{\n  color: {};\n}}\n\
         #workspaces button.active {{\n  background: {};\n}}\n",
        theme.name,
        p.bg.hex(),
        p.fg.hex(),
        p.accent.hex(),
    )
}

/// Render terminal colors (alacritty/kitty-style config).
pub fn render_terminal(theme: &Theme) -> String {
    let p = &theme.palette;
    format!(
        "# Terminal theme: {}\n\
         [colors.primary]\n  background = \"{}\"\n  foreground = \"{}\"\n\
         [colors.normal]\n  black = \"{}\"\n  red = \"{}\"\n  green = \"{}\"\n  yellow = \"{}\"\n  blue = \"{}\"\n",
        theme.name,
        p.bg.hex(),
        p.fg.hex(),
        p.bg.shade(0.5).hex(),
        p.danger.hex(),
        p.success.hex(),
        p.accent.hex(),
        p.accent.shade(0.7).hex(),
    )
}

fn rgba(c: Color) -> String {
    format!("{} {} {} ff", c.r, c.g, c.b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::hex_to_rgb;

    fn theme() -> Theme {
        Theme {
            name: "sigma".into(),
            palette: Palette::from_accent(hex_to_rgb("#3b82f6").unwrap()),
            wallpaper: Some("/usr/share/wallpapers/s.jpg".into()),
            font: "Inter".into(),
            font_size: 11,
        }
    }

    #[test]
    fn test_hyprland_render() {
        let out = render_hyprland(&theme());
        assert!(out.contains("col.active_border"));
        assert!(out.contains("sigma"));
    }

    #[test]
    fn test_waybar_render() {
        let out = render_waybar(&theme());
        assert!(out.contains("window#waybar"));
        assert!(out.contains("#workspaces"));
    }

    #[test]
    fn test_terminal_render() {
        let out = render_terminal(&theme());
        assert!(out.contains("[colors.primary]"));
        assert!(out.contains("background"));
    }
}
