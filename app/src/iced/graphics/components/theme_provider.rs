// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/graphics/theme.slint`: `ThemeProvider`, the component that produced the
//! design tokens and interpolated them when the theme changed.
//!
//! Slint holds the tokens in a `Theme` global as animatable properties, and a
//! global cannot animate — it has no element of its own — so `ThemeProvider` was
//! instanced once at the app root: it read the active flavor, built each token
//! from it, animated the colors and pushed every value into `Theme`, including the
//! per-frame steps of an animation. iced has no global to push into: the tokens
//! reach a `view` as a [`Tokens`] value, so what is left of the component is the
//! interpolation. It is a value too — [`ThemeProvider`], holding a
//! [`ThemeTransition`] between two token sets and handing out the interpolated
//! one.
//!
//! The rules the `.slint` file states, kept:
//!
//! * Only a *user-made* change eases. Startup moves the theme twice before the
//!   first frame — to the configured one, then to what the platform reports — and
//!   must not fade, so a provider starts at rest. A change eases only when the
//!   tokens it is made with say `transitions-enabled`.
//! * 47 colors animate, over `transitions-duration` with CSS `ease`. Everything
//!   else — the two radii, `latte-lavender`, the font sizes and weights, and the
//!   flags themselves — arrives with the target's value on the first frame, which
//!   is what `Theme` did by leaving them out of its `animate` list.
//! * A change that moves no color starts nothing. Arming the transition is such a
//!   change: it touches no animated property, so the `.slint` bindings have
//!   nothing to interpolate.
//!
//! Not ported, because the platform plumbing around the component owns it: the
//! 100ms `startup-timer` and the `caption-dark-changed` callback, which tell the
//! window adapter what the Windows caption buttons should draw, and the 48
//! `changed` forwarders, which existed only because a component cannot bind a
//! global. Resolving which flavor is active — the `Theme` global's `active` and
//! `high-contrast` bindings, which read the configuration and the operating
//! system's own scheme — is the composition root's, and arrives here as a
//! [`Tokens`] built with [`crate::iced_frontend::graphics::theme::Tokens::new`].

use std::time::Duration;

use iced::Color;
use iced::animation::Animation;
use iced::time::Instant;

use crate::iced_frontend::graphics::theme::Tokens;

/// CSS `ease`, which is what `ThemeProvider`'s `easing: ease` means.
use crate::iced_frontend::graphics::widgets::ease::EASE as CSS_EASE;

/// The animation between two token sets.
///
/// One value with one [`Animation`]: it holds the set the change started from, the
/// set it is going to, and the fraction between them.
#[derive(Debug, Clone)]
pub struct ThemeTransition {
    from: Tokens,
    to: Tokens,
    fraction: Animation<f32>,
}

impl ThemeTransition {
    /// A transition that is not moving: `tokens` are both ends of it.
    pub fn rest(tokens: Tokens) -> Self {
        Self {
            from: tokens,
            to: tokens,
            // A finished animation: nothing left to interpolate, so the rest value
            // is the target's own.
            fraction: Animation::new(1.0),
        }
    }

    /// The tokens to draw at `now`.
    ///
    /// The ends' non-animated fields are the target's, so a theme change moves the
    /// radii and the flags the moment it happens.
    pub fn tokens(&self, now: Instant) -> Tokens {
        // A finished animation is its own target. Mixing the two ends at a
        // fraction of `1.0` would land on it within a rounding error, and a theme
        // that rests a hair off its own colors is a color every surface draws.
        if !self.fraction.is_animating(now) {
            return self.to;
        }

        interpolate(&self.from, &self.to, self.progress(now))
    }

    /// Whether the transition still has frames to draw.
    pub fn is_animating(&self, now: Instant) -> bool {
        self.fraction.is_animating(now) && !same_colors(self.from, self.to)
    }

    /// Starts the move to `tokens` from wherever this one has got to.
    fn go(&mut self, tokens: Tokens, now: Instant) {
        // `duration: Theme.transitions-enabled ? Theme.transitions-duration : 0ms`.
        // A zero-length animation completes on the frame it starts, which is how a
        // change the caller did not arm snaps.
        let duration = if tokens.transitions_enabled {
            tokens.transitions_duration
        } else {
            Duration::ZERO
        };

        self.from = self.tokens(now);
        self.to = tokens;
        self.fraction = Animation::new(0.0)
            .duration(duration)
            .easing(CSS_EASE)
            .go(1.0, now);
    }

    fn progress(&self, now: Instant) -> f32 {
        self.fraction.interpolate_with(|fraction| fraction, now)
    }
}

/// `ThemeProvider`: the tokens in effect, and the change that carried them there.
///
/// Owned by the shell, which reads [`ThemeProvider::tokens`] each time it builds a
/// `view` and asks for another frame while [`ThemeProvider::is_animating`].
#[derive(Debug, Clone)]
pub struct ThemeProvider {
    transition: ThemeTransition,
}

impl ThemeProvider {
    /// The provider the app starts on: it draws `tokens` and nothing is in flight,
    /// whatever the tokens say about transitions.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            transition: ThemeTransition::rest(tokens),
        }
    }

    /// `changed`: the active flavor or the contrast setting moved. A change made
    /// with `transitions-enabled` eases over its duration; any other arrives at
    /// once.
    pub fn set(&mut self, tokens: Tokens, now: Instant) {
        self.transition.go(tokens, now);
    }

    /// The tokens to draw this frame.
    pub fn tokens(&self, now: Instant) -> Tokens {
        self.transition.tokens(now)
    }

    /// Whether the theme is still moving, so the caller can ask for another frame.
    pub fn is_animating(&self, now: Instant) -> bool {
        self.transition.is_animating(now)
    }
}

/// The tokens a transition draws at `fraction`: the target's, with every color
/// `ThemeProvider` animates mixed between the two ends.
fn interpolate(from: &Tokens, to: &Tokens, fraction: f32) -> Tokens {
    let mut out = *to;

    out.base = mix(from.base, to.base, fraction);
    out.mantle = mix(from.mantle, to.mantle, fraction);
    out.crust = mix(from.crust, to.crust, fraction);
    out.surface_0 = mix(from.surface_0, to.surface_0, fraction);
    out.surface_1 = mix(from.surface_1, to.surface_1, fraction);
    out.surface_2 = mix(from.surface_2, to.surface_2, fraction);
    out.overlay_0 = mix(from.overlay_0, to.overlay_0, fraction);
    out.overlay_1 = mix(from.overlay_1, to.overlay_1, fraction);
    out.overlay_2 = mix(from.overlay_2, to.overlay_2, fraction);
    out.text = mix(from.text, to.text, fraction);
    out.subtext_0 = mix(from.subtext_0, to.subtext_0, fraction);
    out.subtext_1 = mix(from.subtext_1, to.subtext_1, fraction);
    out.rosewater = mix(from.rosewater, to.rosewater, fraction);
    out.flamingo = mix(from.flamingo, to.flamingo, fraction);
    out.pink = mix(from.pink, to.pink, fraction);
    out.mauve = mix(from.mauve, to.mauve, fraction);
    out.maroon = mix(from.maroon, to.maroon, fraction);
    out.red = mix(from.red, to.red, fraction);
    out.peach = mix(from.peach, to.peach, fraction);
    out.yellow = mix(from.yellow, to.yellow, fraction);
    out.green = mix(from.green, to.green, fraction);
    out.teal = mix(from.teal, to.teal, fraction);
    out.sky = mix(from.sky, to.sky, fraction);
    out.sapphire = mix(from.sapphire, to.sapphire, fraction);
    out.blue = mix(from.blue, to.blue, fraction);
    out.lavender = mix(from.lavender, to.lavender, fraction);

    out.default_text_color = mix(from.default_text_color, to.default_text_color, fraction);
    out.text_inverse = mix(from.text_inverse, to.text_inverse, fraction);
    out.titlebar_background = mix(from.titlebar_background, to.titlebar_background, fraction);

    out.controllers_background = mix(
        from.controllers_background,
        to.controllers_background,
        fraction,
    );
    out.controllers_background_hover = mix(
        from.controllers_background_hover,
        to.controllers_background_hover,
        fraction,
    );
    out.controllers_background_focus = mix(
        from.controllers_background_focus,
        to.controllers_background_focus,
        fraction,
    );
    out.controllers_border = mix(from.controllers_border, to.controllers_border, fraction);
    out.controllers_outline_focus = mix(
        from.controllers_outline_focus,
        to.controllers_outline_focus,
        fraction,
    );

    out.setting_item_background = mix(
        from.setting_item_background,
        to.setting_item_background,
        fraction,
    );
    out.setting_item_background_hover = mix(
        from.setting_item_background_hover,
        to.setting_item_background_hover,
        fraction,
    );
    out.setting_item_background_active = mix(
        from.setting_item_background_active,
        to.setting_item_background_active,
        fraction,
    );
    out.setting_group_border = mix(from.setting_group_border, to.setting_group_border, fraction);
    out.setting_group_danger_border = mix(
        from.setting_group_danger_border,
        to.setting_group_danger_border,
        fraction,
    );

    out.toggle_switch_background = mix(
        from.toggle_switch_background,
        to.toggle_switch_background,
        fraction,
    );
    out.toggle_switch_outline = mix(
        from.toggle_switch_outline,
        to.toggle_switch_outline,
        fraction,
    );
    out.toggle_switch_button = mix(from.toggle_switch_button, to.toggle_switch_button, fraction);
    out.toggle_switch_active = mix(from.toggle_switch_active, to.toggle_switch_active, fraction);

    out.card_background = mix(from.card_background, to.card_background, fraction);
    out.card_border = mix(from.card_border, to.card_border, fraction);

    out.dialog_background = mix(from.dialog_background, to.dialog_background, fraction);
    out.dialog_border = mix(from.dialog_border, to.dialog_border, fraction);

    out
}

/// Whether two token sets agree on everything `ThemeProvider` animates, so a
/// change between them has nothing to draw.
///
/// The fields `Theme` leaves out of its `animate` list are compared by copying
/// them across first: a change to one of those moves at once, and must not start an
/// animation that would show nothing.
fn same_colors(a: Tokens, b: Tokens) -> bool {
    let mut probe = a;

    probe.flavor = b.flavor;
    probe.high_contrast = b.high_contrast;
    probe.controllers_border_radius = b.controllers_border_radius;
    probe.dialog_border_radius = b.dialog_border_radius;
    probe.font_size_base = b.font_size_base;
    probe.font_weight_normal = b.font_weight_normal;
    probe.font_weight_bold = b.font_weight_bold;
    probe.latte_lavender = b.latte_lavender;
    probe.transitions_enabled = b.transitions_enabled;
    probe.transitions_duration = b.transitions_duration;

    probe == b
}

fn mix(from: Color, to: Color, fraction: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * fraction,
        g: from.g + (to.g - from.g) * fraction,
        b: from.b + (to.b - from.b) * fraction,
        a: from.a + (to.a - from.a) * fraction,
    }
}

#[cfg(test)]
mod tests {
    use super::ThemeProvider;
    use crate::iced_frontend::graphics::theme::{Flavor, Tokens};
    use iced::time::Instant;

    fn armed(mut tokens: Tokens) -> Tokens {
        tokens.transitions_enabled = true;

        tokens
    }

    #[test]
    fn a_provider_starts_at_rest_on_the_tokens_it_was_given() {
        // Even armed: startup moves the theme twice before the first frame and
        // must not fade between the two.
        let tokens = armed(Tokens::new(Flavor::Mocha, false));
        let provider = ThemeProvider::new(tokens);
        let now = Instant::now();

        assert_eq!(provider.tokens(now), tokens);
        assert!(!provider.is_animating(now));
    }

    #[test]
    fn a_change_without_transitions_snaps() {
        let mut provider = ThemeProvider::new(Tokens::new(Flavor::Mocha, false));
        let now = Instant::now();
        let latte = Tokens::new(Flavor::Latte, false);

        provider.set(latte, now);

        assert_eq!(provider.tokens(now), latte);
        assert!(!provider.is_animating(now));
    }

    #[test]
    fn a_change_with_transitions_eases_over_their_duration() {
        let mut provider = ThemeProvider::new(Tokens::new(Flavor::Mocha, false));
        let start = Instant::now();
        let latte = armed(Tokens::new(Flavor::Latte, false));

        provider.set(latte, start);

        let duration = latte.transitions_duration;
        let halfway = provider.tokens(start + duration / 2);

        assert!(provider.is_animating(start));
        assert_ne!(halfway.base, latte.base);
        assert_ne!(halfway.base, Tokens::new(Flavor::Mocha, false).base);
        assert_eq!(provider.tokens(start + duration), latte);
        assert!(!provider.is_animating(start + duration));
    }

    #[test]
    fn arming_the_transition_moves_nothing() {
        let mut provider = ThemeProvider::new(Tokens::new(Flavor::Mocha, false));
        let now = Instant::now();

        provider.set(armed(Tokens::new(Flavor::Mocha, false)), now);

        assert!(!provider.is_animating(now));
        assert_eq!(
            provider.tokens(now),
            armed(Tokens::new(Flavor::Mocha, false))
        );
    }

    #[test]
    fn a_field_theme_does_not_animate_arrives_with_the_target() {
        let mut provider = ThemeProvider::new(Tokens::new(Flavor::Mocha, false));
        let start = Instant::now();
        let latte = armed(Tokens::new(Flavor::Latte, false));

        provider.set(latte, start);

        let first = provider.tokens(start);

        assert_eq!(
            first.controllers_border_radius,
            latte.controllers_border_radius
        );
        assert_eq!(first.flavor, Flavor::Latte);
        assert_eq!(first.is_dark(), latte.is_dark());
    }
}
