use gpui::{
    App, Global, Hsla, Pixels, Rgba, SharedString, Window, WindowAppearance, px, transparent_black,
    transparent_white,
};
use std::ops::{Deref, DerefMut};

pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        Theme::global(self)
    }
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub mode: ThemeMode,
    pub colors: ThemeColor,
    pub font_family: SharedString,
    pub font_size: Pixels,
}

impl Deref for Theme {
    type Target = ThemeColor;

    fn deref(&self) -> &Self::Target {
        &self.colors
    }
}

impl DerefMut for Theme {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.colors
    }
}

impl Global for Theme {}

impl From<ThemeMode> for Theme {
    fn from(mode: ThemeMode) -> Self {
        let colors = match mode {
            ThemeMode::Light => ThemeColor::light(),
            ThemeMode::Dark => ThemeColor::dark(),
        };
        let font_size = px(16.);
        let font_family = if cfg!(target_os = "macos") {
            ".SystemUIFont".into()
        } else if cfg!(target_os = "windows") {
            "Segoe UI".into()
        } else {
            "FreeMono".into()
        };
        Theme {
            mode,
            colors,
            font_family,
            font_size,
        }
    }
}

impl Theme {
    /// Returns the global theme reference
    fn global(cx: &App) -> &Theme {
        cx.global::<Theme>()
    }

    /// Initialize the theme
    pub fn init(cx: &mut App) {
        Theme::sync_system_appearance(None, cx);
        // Theme::sync_scrollbar_appearance(cx);
        cx.set_global(Theme::from(ThemeMode::Light));
    }

    /// Sync the theme with the system appearance
    pub fn sync_system_appearance(window: Option<&mut Window>, cx: &mut App) {
        // Better use window.appearance() for avoid error on Linux.
        let appearance = window
            .as_ref()
            .map(|window| window.appearance())
            .unwrap_or_else(|| cx.window_appearance());
        Self::change(appearance, window, cx);
    }

    /// Change the theme to the specified mode
    pub fn change(mode: impl Into<ThemeMode>, window: Option<&mut Window>, cx: &mut App) {
        let mode = mode.into();
        cx.set_global(Theme::from(mode));
        if let Some(window) = window {
            window.refresh();
        }
    }
}

#[derive(Debug, Clone)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl From<WindowAppearance> for ThemeMode {
    fn from(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::Light,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeColor {
    /// Default background color.
    pub background: Hsla,
    /// Default text color.
    pub foreground: Hsla,
    /// Default border color.
    pub border: Hsla,
    /// Transparent color.
    pub transparent: Hsla,
    /// Primary background color.
    pub primary_background: Hsla,
    /// Primary text color.
    pub primary_foreground: Hsla,
    /// Primary background color on hover.
    pub primary_hover: Hsla,
    /// Primary background color on active.
    pub primary_active: Hsla,
    /// Secondary background color.
    pub secondary_background: Hsla,
    /// Secondary text color.
    pub secondary_foreground: Hsla,
    /// Secondary background color on hover.
    pub secondary_hover: Hsla,
    /// Secondary background color on active.
    pub secondary_active: Hsla,
    /// Danger background color.
    pub danger_background: Hsla,
    /// Danger text color.
    pub danger_foreground: Hsla,
    /// Danger background color on hover.
    pub danger_hover: Hsla,
    /// Danger background color on active.
    pub danger_active: Hsla,
}

impl ThemeColor {
    pub fn light() -> Self {
        ThemeColor {
            background: try_parse_color("#ffffff"),
            foreground: try_parse_color("#030712"),
            border: try_parse_color("#e5e7eb"),
            transparent: transparent_white(),
            primary_background: try_parse_color("#8b5cf6"),
            primary_foreground: try_parse_color("#f9fafb"),
            primary_hover: try_parse_color("#7c3aed"),
            primary_active: try_parse_color("#6d28d9"),
            secondary_background: try_parse_color("#f3f4f6"),
            secondary_foreground: try_parse_color("#111827"),
            secondary_hover: try_parse_color("#f0f0f0"),
            secondary_active: try_parse_color("#e5e5e5"),
            danger_background: try_parse_color("#ef4444"),
            danger_foreground: try_parse_color("#fef2f2"),
            danger_hover: try_parse_color("#f87171"),
            danger_active: try_parse_color("#dc2626"),
        }
    }

    pub fn dark() -> Self {
        ThemeColor {
            background: try_parse_color("#030712"),
            foreground: try_parse_color("#f9fafb"),
            border: try_parse_color("#1f2937"),
            transparent: transparent_black(),
            primary_background: try_parse_color("#8b5cf6"),
            primary_foreground: try_parse_color("#f9fafb"),
            primary_hover: try_parse_color("#7c3aed"),
            primary_active: try_parse_color("#6d28d9"),
            secondary_background: try_parse_color("#1f2937"),
            secondary_foreground: try_parse_color("#f9fafb"),
            secondary_hover: try_parse_color("#1a1a1a"),
            secondary_active: try_parse_color("#262626"),
            danger_background: try_parse_color("#7f1d1d"),
            danger_foreground: try_parse_color("#fef2f2"),
            danger_hover: try_parse_color("#8b2020"),
            danger_active: try_parse_color("#661717"),
        }
    }
}

/// Try to parse HEX color, `#RRGGBB` or `#RRGGBBAA`
fn try_parse_color(color: &str) -> Hsla {
    let rgba = Rgba::try_from(color).expect("Failed to parse color: {color}");
    Hsla::from(rgba)
}
