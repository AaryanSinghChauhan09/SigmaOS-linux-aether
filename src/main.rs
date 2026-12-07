//! aether — SigmaOS-style theming CLI.

use sigmaos_linux_aether::{
    hex_to_rgb, render_hyprland, render_terminal, render_waybar, Palette, Theme,
};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let accent = args.first().map(|s| s.as_str()).unwrap_or("#3b82f6");
    let color = match hex_to_rgb(accent) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("aether: {e}");
            std::process::exit(1);
        }
    };
    let theme = Theme {
        name: "custom".into(),
        palette: Palette::from_accent(color),
        wallpaper: None,
        font: "Inter".into(),
        font_size: 11,
    };
    let which = args.get(1).map(|s| s.as_str()).unwrap_or("all");
    match which {
        "hyprland" => print!("{}", render_hyprland(&theme)),
        "waybar" => print!("{}", render_waybar(&theme)),
        "terminal" => print!("{}", render_terminal(&theme)),
        _ => {
            print!("{}", render_hyprland(&theme));
            print!("{}", render_waybar(&theme));
            print!("{}", render_terminal(&theme));
        }
    }
}
