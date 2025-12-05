use super::Platform;
use gpui::{
    App, Global, Hsla, Pixels, Rgba, SharedString, Window, WindowAppearance, black, px,
    transparent_black, transparent_white, white,
};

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
    /// The theme mode
    pub mode: ThemeMode,
    pub colors: ThemeColor,
    /// The font family for the application, default is `.SystemUIFont`.
    pub font_family: SharedString,
    /// The base font size for the application, default is 16px.
    pub font_size: Pixels,
    /// Radius for the general elements.
    pub radius: Pixels,
}

impl std::ops::Deref for Theme {
    type Target = ThemeColor;

    fn deref(&self) -> &Self::Target {
        &self.colors
    }
}

impl std::ops::DerefMut for Theme {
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
        let font_family = match Platform::current() {
            Platform::Mac => ".SystemUIFont".into(),
            Platform::Windows => "Segoe UI".into(),
            Platform::Linux => "FreeMono".into(),
        };
        Theme {
            mode,
            colors,
            font_family,
            font_size: px(16.),
            radius: px(6.),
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
    /// Muted background color.
    pub muted_background: Hsla,
    /// Muted text color.
    pub muted_foreground: Hsla,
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
            background: white(),
            foreground: black(),
            border: Color::Neutral.step(2),
            transparent: transparent_white(),
            muted_background: Color::Neutral.step(1),
            muted_foreground: Color::Neutral.step(5),
            primary_background: Color::Violet.step(5),
            primary_foreground: Color::Violet.step(0),
            primary_hover: Color::Violet.step(4),
            primary_active: Color::Violet.step(6),
            secondary_background: Color::Neutral.step(1),
            secondary_foreground: Color::Neutral.step(8),
            secondary_hover: Color::Neutral.step(2),
            secondary_active: Color::Neutral.step(3),
            danger_background: Color::Red.step(5),
            danger_foreground: Color::Red.step(0),
            danger_hover: Color::Red.step(4),
            danger_active: Color::Red.step(6),
        }
    }

    pub fn dark() -> Self {
        ThemeColor {
            background: black(),
            foreground: white(),
            border: Color::Neutral.step(8),
            transparent: transparent_black(),
            muted_background: Color::Neutral.step(9),
            muted_foreground: Color::Neutral.step(5),
            primary_background: Color::Violet.step(6),
            primary_foreground: Color::Violet.step(0),
            primary_hover: Color::Violet.step(5),
            primary_active: Color::Violet.step(7),
            secondary_background: Color::Neutral.step(8),
            secondary_foreground: Color::Neutral.step(1),
            secondary_hover: Color::Neutral.step(7),
            secondary_active: Color::Neutral.step(6),
            danger_background: Color::Red.step(6),
            danger_foreground: Color::Red.step(0),
            danger_hover: Color::Red.step(5),
            danger_active: Color::Red.step(7),
        }
    }
}

/// Try to parse HEX color, `#RRGGBB` or `#RRGGBBAA`
fn try_parse_color(color: &str) -> Hsla {
    let rgba = Rgba::try_from(color).expect("Failed to parse color: {color}");
    Hsla::from(rgba)
}

macro_rules! color_macro {
    ([$(($name:ident, [$($hex:expr),*])),*]) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        enum Color {
            $($name,)*
        }

        impl std::fmt::Display for Color {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    $(Color::$name => write!(f, stringify!($name)),)*
                }
            }
        }

        impl From<&str> for Color {
            fn from(value: &str) -> Self {
                $(
                    if value.eq_ignore_ascii_case(stringify!($name)) {
                        return Color::$name;
                    }
                )*
                Color::Gray
            }
        }

        impl From<SharedString> for Color {
            fn from(value: SharedString) -> Self {
                value.as_ref().into()
            }
        }

        impl Color {
            fn step(&self, step: usize) -> Hsla {
                match self {
                    $(
                        Color::$name => {
                            match [$($hex,)*].get(step) {
                                Some(color) => try_parse_color(color),
                                None => Hsla::default(),
                            }
                        }
                    )*
                }
            }
        }
    };
}

color_macro!([
    (
        Neutral,
        [
            "#fafafa", "#f5f5f5", "#e5e5e5", "#d4d4d4", "#a3a3a3", "#737373", "#525252", "#404040",
            "#262626", "#171717", "#0a0a0a"
        ]
    ),
    (
        Gray,
        [
            "#f9fafb", "#f3f4f6", "#e5e7eb", "#d1d5db", "#9ca3af", "#6b7280", "#4b5563", "#374151",
            "#1f2937", "#111827", "#030712"
        ]
    ),
    (
        Red,
        [
            "#fef2f2", "#fee2e2", "#fecaca", "#fca5a5", "#f87171", "#ef4444", "#dc2626", "#b91c1c",
            "#991b1b", "#7f1d1d", "#450a0a"
        ]
    ),
    (
        Violet,
        [
            "#f5f3ff", "#ede9fe", "#ddd6fe", "#c4b5fd", "#a78bfa", "#8b5cf6", "#7c3aed", "#6d28d9",
            "#5b21b6", "#4c1d95", "#1e1b4b"
        ]
    )
]);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color() {
        assert_eq!(Color::Gray.to_string(), "Gray");
        assert_eq!(format!("{}", Color::Violet), "Violet");
        assert_eq!(format!("{:?}", Color::Violet), "Violet");

        let color = Color::Violet;
        assert_eq!(color.step(0), try_parse_color("#f5f3ff"));
        assert_eq!(color.step(2), try_parse_color("#ddd6fe"));
        assert_eq!(color.step(100), Hsla::default());
        let color = Color::from("vIoLet");
        assert_eq!(color, Color::Violet);
    }
}
