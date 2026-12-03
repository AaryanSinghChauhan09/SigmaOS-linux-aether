//! SigmaOS-linux-aether component.
//!
//! Rust implementation of `AaryanSinghChauhan09/aether`: "native SigmaOS theming made
//! easy" (upstream: Go tool generating theme configs).
//!
//! This port implements the theme domain model: color palettes (wall-
//! paper-derived accent, bg/fg), theme definitions, and config generation
//! for Hyprland/Waybar/terminal — the logic upstream's Go binary emits.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod apply;
pub mod color;
pub mod error;
pub mod theme;

pub use color::{Color, Palette, hex_to_rgb, rgb_to_hex};
pub use error::AetherError;
pub use apply::{PlannedWrite, ThemeTarget, apply_theme, plan_apply};
pub use theme::{Theme, ThemeSet, render_hyprland, render_terminal, render_waybar};
