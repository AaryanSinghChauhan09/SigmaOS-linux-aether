//! Theme applier — write generated configs to the user's config dirs.
//!
//! Upstream aether applies themes by writing Hyprland/Waybar/terminal
//! configs and setting the wallpaper. This port models that: render each
//! fragment to its target path under a config root (defaults to $HOME).

use std::path::PathBuf;

use crate::theme::{render_hyprland, render_terminal, render_waybar, Theme};

/// Where theme configs get written.
#[derive(Debug, Clone)]
pub struct ThemeTarget {
    /// Config root (usually `$HOME/.config`).
    pub config_root: PathBuf,
    /// Hyprland colors file (`hyprland/colors.conf`).
    pub hyprland_colors: PathBuf,
    /// Waybar CSS (`waybar/style.css`).
    pub waybar_css: PathBuf,
    /// Terminal config (`foot/foot.ini`).
    pub foot_ini: PathBuf,
    /// Wallpaper path (optional symlink/copy target).
    pub wallpaper: PathBuf,
}

impl Default for ThemeTarget {
    /// Default target under `$HOME/.config`.
    fn default() -> Self {
        let home = PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into()));
        let root = home.join(".config");
        Self {
            hyprland_colors: root.join("hyprland/colors.conf"),
            waybar_css: root.join("waybar/style.css"),
            foot_ini: root.join("foot/foot.ini"),
            wallpaper: home.join(".local/share/wallpapers/current"),
            config_root: root,
        }
    }
}

impl ThemeTarget {
    /// Target under an arbitrary config root (for tests).
    pub fn under(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        Self {
            hyprland_colors: root.join("hyprland/colors.conf"),
            waybar_css: root.join("waybar/style.css"),
            foot_ini: root.join("foot/foot.ini"),
            wallpaper: root.join("wallpaper"),
            config_root: root,
        }
    }
}

/// A file write planned by the applier.
#[derive(Debug, Clone)]
pub struct PlannedWrite {
    /// Target path.
    pub path: PathBuf,
    /// Content to write.
    pub content: String,
}

/// Plan writes for a theme (no I/O).
pub fn plan_apply(theme: &Theme, target: &ThemeTarget) -> Vec<PlannedWrite> {
    vec![
        PlannedWrite {
            path: target.hyprland_colors.clone(),
            content: render_hyprland(theme),
        },
        PlannedWrite {
            path: target.waybar_css.clone(),
            content: render_waybar(theme),
        },
        PlannedWrite {
            path: target.foot_ini.clone(),
            content: render_terminal(theme),
        },
    ]
}

/// Apply a theme: create parent dirs and write all config files.
pub fn apply_theme(
    theme: &Theme,
    target: &ThemeTarget,
) -> Result<Vec<PathBuf>, crate::AetherError> {
    let mut written = Vec::new();
    for w in plan_apply(theme, target) {
        if let Some(parent) = w.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&w.path, &w.content)?;
        written.push(w.path);
    }
    // Wallpaper: symlink if theme specifies one.
    if let Some(wp) = &theme.wallpaper {
        if let Some(parent) = target.wallpaper.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let _ = std::fs::remove_file(&target.wallpaper);
        #[cfg(unix)]
        std::os::unix::fs::symlink(wp, &target.wallpaper)?;
        #[cfg(not(unix))]
        std::fs::copy(wp, &target.wallpaper)?;
        written.push(target.wallpaper.clone());
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::hex_to_rgb;
    use crate::color::Palette;

    fn theme() -> Theme {
        Theme {
            name: "test".into(),
            palette: Palette::from_accent(hex_to_rgb("#ff0000").unwrap()),
            wallpaper: None,
            font: "Inter".into(),
            font_size: 11,
        }
    }

    #[test]
    fn test_plan_apply() {
        let dir = std::env::temp_dir().join("aether-apply-test");
        let target = ThemeTarget::under(&dir);
        let writes = plan_apply(&theme(), &target);
        assert_eq!(writes.len(), 3);
        assert!(writes.iter().any(|w| w.path.ends_with("colors.conf")));
        assert!(writes.iter().any(|w| w.path.ends_with("style.css")));
        assert!(writes.iter().any(|w| w.path.ends_with("foot.ini")));
    }

    #[test]
    fn test_apply_writes_files() {
        let dir = std::env::temp_dir().join("aether-apply-real");
        let target = ThemeTarget::under(&dir);
        let written = apply_theme(&theme(), &target).unwrap();
        assert_eq!(written.len(), 3);
        assert!(target.hyprland_colors.exists());
        assert!(target.waybar_css.exists());
        let content = std::fs::read_to_string(&target.waybar_css).unwrap();
        assert!(content.contains("window#waybar"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
