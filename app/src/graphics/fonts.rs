// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The two fonts the interface embeds.
//!
//! Both are registered by the composition root through
//! `iced::Application::font`, so naming their family here is all a `view` needs
//! to reach them.

/// The body face: Comfortaa with Nunito's digits merged in
/// (`tools/merge-digit-font.py`).
pub const BODY_FAMILY: &str = "Comfortaa Nunito";

/// The monospace face, for code in the content views.
pub const MONO_FAMILY: &str = "Fira Code";

/// `ComfortaaNunito.ttf`, as registered by `Application::font`.
pub const BODY_BYTES: &[u8] = crate::assets::fonts::BODY;

/// `FiraCode-VF.ttf`, as registered by `Application::font`.
pub const MONO_BYTES: &[u8] = crate::assets::fonts::MONO;

/// Every embedded font, in registration order.
pub fn all() -> [&'static [u8]; 2] {
    [BODY_BYTES, MONO_BYTES]
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use iced::advanced::graphics::text::{self, Paragraph as GraphicsParagraph, cosmic_text};
    use iced::advanced::text::{LineHeight, Paragraph as _, Shaping, Text, Wrapping};
    use iced::{Font, Pixels, Size, alignment, font};

    fn load_embedded_fonts() {
        let mut system = text::font_system().write().expect("write font system");
        for bytes in super::all() {
            system.load_font(Cow::Borrowed(bytes));
        }
    }

    fn shape(family: &'static str, weight: font::Weight, content: &str) -> GraphicsParagraph {
        GraphicsParagraph::with_text(Text {
            content,
            bounds: Size::INFINITE,
            size: Pixels(24.0),
            line_height: LineHeight::Relative(1.2),
            font: Font {
                family: font::Family::Name(family),
                weight,
                ..Font::DEFAULT
            },
            align_x: iced::widget::text::Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: Shaping::Auto,
            wrapping: Wrapping::None,
        })
    }

    fn assert_all_glyphs_in_family(
        paragraph: &GraphicsParagraph,
        expected_family: &str,
        expected_weight: u16,
    ) {
        let mut system = text::font_system().write().expect("write font system");
        let db = system.raw().db();
        let mut glyph_count = 0;

        for run in paragraph.buffer().layout_runs() {
            for glyph in run.glyphs {
                glyph_count += 1;
                let face = db.face(glyph.font_id).expect("glyph face exists");
                let matches_family = face
                    .families
                    .iter()
                    .any(|(name, _)| name.eq_ignore_ascii_case(expected_family));
                assert!(
                    matches_family,
                    "expected family {expected_family:?} for weight {expected_weight}, got {:?}",
                    face.families
                );
                assert_eq!(glyph.font_weight.0, expected_weight);
            }
        }

        assert!(glyph_count > 0, "paragraph should produce glyphs");
    }

    #[test]
    fn comfortaa_nunito_variable_weights_stay_in_family_and_vary_metrics() {
        load_embedded_fonts();

        for (weight, numeric) in [
            (font::Weight::Light, 300),
            (font::Weight::Normal, 400),
            (font::Weight::Medium, 500),
            (font::Weight::Semibold, 600),
            (font::Weight::Bold, 700),
        ] {
            let paragraph = shape(super::BODY_FAMILY, weight, "Hello 12345");
            assert_all_glyphs_in_family(&paragraph, super::BODY_FAMILY, numeric);
        }

        let regular = shape(super::BODY_FAMILY, font::Weight::Normal, "BHIJKL");
        let bold = shape(super::BODY_FAMILY, font::Weight::Bold, "BHIJKL");
        assert!(
            bold.min_width() > regular.min_width(),
            "bold advance width ({}) should exceed regular ({})",
            bold.min_width(),
            regular.min_width(),
        );

        let ink = |paragraph: &GraphicsParagraph| -> u64 {
            let mut system = text::font_system().write().expect("write font system");
            let mut cache = cosmic_text::SwashCache::new();
            paragraph
                .buffer()
                .layout_runs()
                .flat_map(|run| run.glyphs.iter())
                .filter_map(|glyph| {
                    let physical = glyph.physical((0.0, 0.0), 1.0);
                    cache.get_image_uncached(system.raw(), physical.cache_key)
                })
                .map(|image| {
                    image
                        .data
                        .iter()
                        .map(|&alpha| u64::from(alpha))
                        .sum::<u64>()
                })
                .sum()
        };

        let native_ink = |paragraph: &GraphicsParagraph| -> u64 {
            let mut system = text::font_system().write().expect("write font system");
            let mut rasterizer = text::Rasterizer::new();
            paragraph
                .buffer()
                .layout_runs()
                .flat_map(|run| run.glyphs.iter())
                .filter_map(|glyph| {
                    let physical = glyph.physical((0.0, 0.0), 1.0);
                    rasterizer.rasterize(system.raw(), physical.cache_key)
                })
                .map(|image| {
                    image
                        .data
                        .iter()
                        .map(|&alpha| u64::from(alpha))
                        .sum::<u64>()
                })
                .sum()
        };

        assert!(
            ink(&bold) > ink(&regular),
            "bold rasterized glyphs should have more ink than regular",
        );
        let reg_native = native_ink(&regular);
        let bold_native = native_ink(&bold);
        assert!(
            reg_native > 0,
            "regular native rasterized glyphs should produce ink",
        );
        assert!(
            bold_native > reg_native,
            "bold native rasterized glyphs ({bold_native}) should have more ink than regular ({reg_native})",
        );
    }

    #[test]
    fn fira_code_variable_weights_stay_in_family() {
        load_embedded_fonts();

        for (weight, numeric) in [
            (font::Weight::Light, 300),
            (font::Weight::Normal, 400),
            (font::Weight::Medium, 500),
            (font::Weight::Semibold, 600),
            (font::Weight::Bold, 700),
        ] {
            let paragraph = shape(super::MONO_FAMILY, weight, "fn main() {}");
            assert_all_glyphs_in_family(&paragraph, super::MONO_FAMILY, numeric);
        }
    }
}
