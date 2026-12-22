// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The design tokens, ported from `ui/graphics/theme.slint`.
//!
//! [`Tokens`] is one resolved theme: the 26 Catppuccin colors of the active
//! flavor plus every semantic token derived from them. It is `Copy` and cheap to
//! pass by value, which is how widget styles reach a `view` — iced has no global
//! to read them from.

pub mod palette;
pub mod provider;

pub use provider::{ThemeProvider, ThemeTransition};

use std::time::Duration;

use iced::{Color, Font};

use palette::Palette;

/// The four Catppuccin flavors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Flavor {
    Latte,
    Frappe,
    #[default]
    Macchiato,
    Mocha,
}

impl Flavor {
    /// The name the configuration stores, e.g. `"Mocha"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Latte => "Latte",
            Self::Frappe => "Frappe",
            Self::Macchiato => "Macchiato",
            Self::Mocha => "Mocha",
        }
    }

    /// The flavor a configuration value names, falling back to the default one.
    pub fn from_name(name: &str) -> Self {
        match name {
            "Latte" => Self::Latte,
            "Frappe" => Self::Frappe,
            "Macchiato" => Self::Macchiato,
            _ => Self::Mocha,
        }
    }

    /// The flavor the configured appearance resolves to, following the
    /// platform's scheme when the setting asks for it.
    pub fn resolve(configured: &str, follow_system: bool, system_dark: bool) -> Self {
        if follow_system {
            return if system_dark {
                Self::Mocha
            } else {
                Self::Latte
            };
        }

        Self::from_name(configured)
    }

    /// Whether the flavor paints a dark interface.
    pub const fn is_dark(self) -> bool {
        !matches!(self, Self::Latte)
    }

    pub const fn palette(self) -> &'static Palette {
        match self {
            Self::Latte => &palette::LATTE,
            Self::Frappe => &palette::FRAPPE,
            Self::Macchiato => &palette::MACCHIATO,
            Self::Mocha => &palette::MOCHA,
        }
    }
}

/// A resolved theme: every color, length and font the interface draws with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    pub flavor: Flavor,
    pub high_contrast: bool,
    dark: bool,
    palette: Palette,

    // The palette, flattened because `Theme` exposed it that way and every call
    // site names it directly.
    pub base: Color,
    pub mantle: Color,
    pub crust: Color,
    pub surface_0: Color,
    pub surface_1: Color,
    pub surface_2: Color,
    pub overlay_0: Color,
    pub overlay_1: Color,
    pub overlay_2: Color,
    pub text: Color,
    pub subtext_0: Color,
    pub subtext_1: Color,
    pub rosewater: Color,
    pub flamingo: Color,
    pub pink: Color,
    pub mauve: Color,
    pub red: Color,
    pub maroon: Color,
    pub peach: Color,
    pub yellow: Color,
    pub green: Color,
    pub teal: Color,
    pub sky: Color,
    pub sapphire: Color,
    pub blue: Color,
    pub lavender: Color,

    pub default_text_color: Color,
    pub text_inverse: Color,
    pub titlebar_background: Color,

    pub controllers_background: Color,
    pub controllers_background_hover: Color,
    pub controllers_background_focus: Color,
    pub controllers_border: Color,
    pub controllers_outline_focus: Color,
    pub controllers_border_radius: f32,

    pub setting_item_background: Color,
    pub setting_item_background_hover: Color,
    pub setting_item_background_active: Color,
    pub setting_group_border: Color,
    pub setting_group_danger_border: Color,

    pub toggle_switch_background: Color,
    pub toggle_switch_outline: Color,
    pub toggle_switch_button: Color,
    pub toggle_switch_active: Color,

    pub card_background: Color,
    pub card_border: Color,

    pub dialog_background: Color,
    pub dialog_border: Color,
    pub dialog_border_radius: f32,

    pub font_size_base: f32,
    pub font_weight_normal: iced::font::Weight,
    pub font_weight_bold: iced::font::Weight,

    /// Always Latte's lavender, whatever the active flavor: the add-account
    /// dialog's "create" controls are that color in every theme.
    pub latte_lavender: Color,

    /// Whether a theme change eases over [`Tokens::transitions_duration`].
    /// Startup must not animate, so the composition root leaves this off until
    /// the user makes a change.
    pub transitions_enabled: bool,
    pub transitions_duration: Duration,
}

impl Default for Tokens {
    fn default() -> Self {
        Self::new(Flavor::default(), false)
    }
}

impl Tokens {
    pub fn new(flavor: Flavor, high_contrast: bool) -> Self {
        let p = *flavor.palette();
        let dark = flavor.is_dark();
        let hc = high_contrast;

        // The hairline is translucent lavender except under high contrast, and
        // Mocha is deliberately thinner than the other two dark flavors.
        let controllers_border = if hc {
            p.overlay2
        } else {
            let alpha = if dark {
                if flavor == Flavor::Mocha { 0.18 } else { 0.48 }
            } else {
                0.58
            };
            with_alpha(p.lavender, alpha)
        };

        Self {
            flavor,
            high_contrast,
            dark,
            palette: p,

            base: p.base,
            mantle: p.mantle,
            crust: p.crust,
            surface_0: p.surface0,
            surface_1: p.surface1,
            surface_2: p.surface2,
            overlay_0: p.overlay0,
            overlay_1: p.overlay1,
            overlay_2: p.overlay2,
            text: p.text,
            subtext_0: p.subtext0,
            subtext_1: p.subtext1,
            rosewater: p.rosewater,
            flamingo: p.flamingo,
            pink: p.pink,
            mauve: p.mauve,
            red: p.red,
            maroon: p.maroon,
            peach: p.peach,
            yellow: p.yellow,
            green: p.green,
            teal: p.teal,
            sky: p.sky,
            sapphire: p.sapphire,
            blue: p.blue,
            lavender: p.lavender,

            default_text_color: if hc && matches!(flavor, Flavor::Mocha | Flavor::Macchiato) {
                Color::WHITE
            } else {
                p.text
            },
            text_inverse: if flavor == Flavor::Latte {
                palette::MOCHA.text
            } else {
                palette::LATTE.text
            },
            titlebar_background: p.surface0,

            controllers_background: if dark { p.surface1 } else { p.crust },
            controllers_background_hover: if dark { p.surface2 } else { p.surface0 },
            controllers_background_focus: if dark { p.surface2 } else { p.surface0 },
            controllers_border,
            // Latte keeps its lavender focus ring even in high contrast.
            controllers_outline_focus: if hc && dark { p.overlay2 } else { p.lavender },
            controllers_border_radius: if dark { 6.0 } else { 4.0 },

            setting_item_background: if dark { p.surface0 } else { p.mantle },
            setting_item_background_hover: if dark { p.surface1 } else { p.crust },
            setting_item_background_active: if dark { p.surface2 } else { p.surface0 },
            // Dark flavors draw no group hairline unless high contrast, and
            // Mocha's high-contrast border points at Latte's overlay2. Both are
            // upstream slips, reproduced so the two frontends look the same.
            setting_group_border: if hc {
                if flavor == Flavor::Mocha {
                    palette::LATTE.overlay2
                } else {
                    p.overlay2
                }
            } else if dark {
                Color::TRANSPARENT
            } else {
                p.crust
            },
            setting_group_danger_border: p.red,

            toggle_switch_background: if dark { p.surface1 } else { p.crust },
            toggle_switch_outline: p.overlay2,
            toggle_switch_button: p.overlay2,
            toggle_switch_active: if dark { p.blue } else { p.lavender },

            card_background: if dark { p.surface0 } else { p.mantle },
            card_border: if hc {
                p.overlay2
            } else if dark {
                p.surface1
            } else {
                p.crust
            },

            dialog_background: if dark { p.base } else { p.crust },
            // The dark hairline is fixed; high contrast swaps it for overlay2
            // everywhere but Frappe, which stays at the hairline.
            dialog_border: if dark {
                if hc && flavor != Flavor::Frappe {
                    p.overlay2
                } else {
                    Color::from_rgb8(0x38, 0x3b, 0x41)
                }
            } else {
                p.crust
            },
            dialog_border_radius: 10.0,

            font_size_base: 16.0,
            font_weight_normal: iced::font::Weight::Normal,
            font_weight_bold: iced::font::Weight::Bold,

            latte_lavender: palette::LATTE.lavender,

            transitions_enabled: false,
            transitions_duration: Duration::from_millis(300),
        }
    }

    /// Whether the interface paints a dark background.
    pub const fn is_dark(&self) -> bool {
        self.dark
    }

    /// The embedded text face. Registered by the composition root.
    pub fn body_font(&self) -> Font {
        Font {
            family: iced::font::Family::Name(crate::graphics::fonts::BODY_FAMILY),
            weight: self.font_weight_normal,
            ..Font::DEFAULT
        }
    }

    /// The embedded monospace face, for code in the content views.
    pub fn mono_font(&self) -> Font {
        Font {
            family: iced::font::Family::Name(crate::graphics::fonts::MONO_FAMILY),
            ..Font::DEFAULT
        }
    }

    /// The iced theme handed to the runtime. Widgets this crate does not style
    /// (a tooltip, a `pick_list` menu) still read it, so its palette is the
    /// active one rather than iced's default.
    pub fn theme(&self) -> iced::Theme {
        iced::Theme::custom(
            self.flavor.name(),
            iced::theme::Palette {
                background: self.base,
                text: self.default_text_color,
                primary: self.lavender,
                success: self.green,
                danger: self.red,
                warning: self.yellow,
            },
        )
    }
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

#[cfg(test)]
mod tests {
    use super::Flavor;

    #[test]
    fn following_the_system_uses_the_platform_scheme() {
        assert_eq!(Flavor::resolve("Latte", true, true), Flavor::Mocha);
        assert_eq!(Flavor::resolve("Mocha", true, false), Flavor::Latte);
    }

    #[test]
    fn not_following_the_system_uses_the_configured_flavor() {
        assert_eq!(Flavor::resolve("Latte", false, true), Flavor::Latte);
        assert_eq!(
            Flavor::resolve("Macchiato", false, false),
            Flavor::Macchiato
        );
        assert_eq!(Flavor::resolve("unknown", false, false), Flavor::Mocha);
    }
}
