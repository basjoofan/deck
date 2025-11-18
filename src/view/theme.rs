use gpui::{App, Global, Hsla, Pixels, Rgba, SharedString, Window, WindowAppearance, px};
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
        // cx.set_global(Theme::from(ThemeMode::Light));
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
    /// Default border color
    pub border: Hsla,
}

impl ThemeColor {
    pub fn light() -> Self {
        ThemeColor {
            background: try_parse_color("#ffffff"),
            foreground: try_parse_color("#000000"),
            border: try_parse_color("#ffffff"),
        }
    }

    pub fn dark() -> Self {
        ThemeColor {
            background: try_parse_color("#0a0a0a"),
            foreground: try_parse_color("#ffffff"),
            border: try_parse_color("#0a0a0a"),
        }
    }
}

/// Try to parse HEX color, `#RRGGBB` or `#RRGGBBAA`
fn try_parse_color(color: &str) -> Hsla {
    let rgba = Rgba::try_from(color).expect("Failed to parse color: {color}");
    Hsla::from(rgba)
}
