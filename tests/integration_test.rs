//! Integration tests for sigmaos-linux-aether.

use sigmaos_linux_aether::*;

#[test]
fn test_theme_generation() {
    let p = Palette::from_accent(hex_to_rgb("#ff6600").unwrap());
    let t = Theme {
        name: "warm".into(),
        palette: p,
        wallpaper: None,
        font: "Mono".into(),
        font_size: 12,
    };
    assert!(render_hyprland(&t).contains("warm"));
    assert!(render_waybar(&t).contains("#workspaces"));
    assert!(render_terminal(&t).contains("[colors.primary]"));
}

#[test]
fn test_color_roundtrip() {
    let c = hex_to_rgb("#abcdef").unwrap();
    assert_eq!(rgb_to_hex(c), "#abcdef");
}
