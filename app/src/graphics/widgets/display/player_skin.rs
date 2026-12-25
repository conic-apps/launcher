// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The player skin raster: the square head the account surfaces draw at their
//! own sizes, the bundled default skins the launcher ships, and the front face
//! of a cape texture.

use base64::{Engine, engine::general_purpose};
use iced::widget::image::Handle;

/// `GameState.current-account-avatar`: the title bar's chip and the game screen's
/// summary both draw it at 56px.
pub(crate) const CHIP_SIZE: u32 = 56;
/// `AccountSummaryState.avatar`: the summary's current-account card.
pub(crate) const CARD_SIZE: u32 = 44;
/// `AccountSummaryState.others[].avatar`: one row of the summary's list.
pub(crate) const ROW_SIZE: u32 = 24;
/// `AccountDetailsState.avatar`: the details overlay's header.
pub(crate) const DETAILS_SIZE: u32 = 64;
/// `LaunchState.account-avatar`: the launch screen's hero avatar.
pub(crate) const HERO_SIZE: u32 = 48;
/// The add-account profile rows' heads.
pub(crate) const PROFILE_HEAD_SIZE: u32 = 28;

/// The current account's head, cropped once per size it is drawn at.
///
/// The sizes the account surfaces ask for are part of the projection, so a `view`
/// never decodes a skin.
#[derive(Clone, Default)]
pub struct Heads {
    /// [`CHIP_SIZE`]: the title bar's chip and the game screen's summary.
    pub chip: Option<Handle>,
    /// [`CARD_SIZE`]: the summary's current-account card.
    pub card: Option<Handle>,
    /// [`DETAILS_SIZE`]: the details overlay's header.
    pub details: Option<Handle>,
    /// [`HERO_SIZE`]: the launch screen's hero avatar.
    pub hero: Option<Handle>,
}

/// The four heads an account's own skin draws at the sizes the surfaces use.
pub(crate) fn heads(skin_url: Option<&str>, uuid: &str) -> Heads {
    Heads {
        chip: head(skin_url, uuid, CHIP_SIZE),
        card: head(skin_url, uuid, CARD_SIZE),
        details: head(skin_url, uuid, DETAILS_SIZE),
        hero: head(skin_url, uuid, HERO_SIZE),
    }
}

/// The head a surface draws at `size` pixels square, from the skin at `skin_url`
/// or the default `uuid` picks when it has none.
///
/// `None` when the skin cannot be decoded and the UUID does not pick a bundled
/// default.
pub(crate) fn head(skin_url: Option<&str>, uuid: &str, size: u32) -> Option<Handle> {
    let size = size.max(1);
    let pixels = skin_pixels(skin_url, uuid, size)?;

    Some(Handle::from_rgba(size, size, pixels))
}

/// The desaturated bundled Steve a logged-out surface draws at `size` pixels.
pub(crate) fn unlogged_head(size: u32) -> Option<Handle> {
    let size = size.max(1);
    let pixels = grayscale(&default_skin_pixels("steve", "wide", size)?);

    Some(Handle::from_rgba(size, size, pixels))
}

/// The head of a profile that is not stored yet, from its skin URL and UUID.
pub(crate) fn profile_head(skin_url: Option<&str>, uuid: &str, size: u32) -> Option<Handle> {
    head(skin_url, uuid, size)
}

/// The head of an account's skin URL, or of the default its UUID picks when it
/// has none or the stored URL was not downloaded into a data URL.
fn skin_pixels(skin_url: Option<&str>, uuid: &str, size: u32) -> Option<Vec<u8>> {
    let texture = skin_url
        .and_then(decode_skin_url)
        .or_else(|| decode(default_skin(uuid)?.texture))?;

    Some(head_pixels(&texture, size))
}

/// The head of a bundled default skin, by the two names a [`DefaultSkin`] carries.
fn default_skin_pixels(texture_name: &str, model_type: &str, size: u32) -> Option<Vec<u8>> {
    let skin = DEFAULT_SKINS
        .iter()
        .find(|skin| skin.texture_name == texture_name && skin.model_type == model_type)?;

    Some(head_pixels(&decode(skin.texture)?, size))
}

/// `filter: grayscale(1)`, in the CSS filter's own luminance weights.
fn grayscale(pixels: &[u8]) -> Vec<u8> {
    pixels
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|pixel| {
            let luminance =
                (0.2126 * pixel[0] as f32 + 0.7152 * pixel[1] as f32 + 0.0722 * pixel[2] as f32)
                    .round() as u8;

            [luminance, luminance, luminance, pixel[3]]
        })
        .collect()
}

/// Decodes a `data:` URL, which is how a downloaded skin is stored. A skin that
/// could not be downloaded stays an http URL, which is not one of these.
pub(crate) fn decode_skin_url(url: &str) -> Option<image::RgbaImage> {
    if !url.starts_with("data:") {
        return None;
    }
    let (_, data) = url.split_once(',')?;
    let bytes = general_purpose::STANDARD_NO_PAD
        .decode(data)
        .or_else(|_| general_purpose::STANDARD.decode(data))
        .ok()?;

    decode(&bytes)
}

fn decode(bytes: &[u8]) -> Option<image::RgbaImage> {
    image::load_from_memory(bytes)
        .ok()
        .map(|image| image.into_rgba8())
}

/// The head of `skin`, square and straight-alpha: the face, inset by the margin the
/// avatar's ring sits in, with the hat layer composited over it.
///
/// The corners are left square — iced's `image` widget rounds the raster with its
/// own border radius.
fn head_pixels(skin: &image::RgbaImage, size: u32) -> Vec<u8> {
    let size = size.max(1);
    // An HD skin crops the same face: the texture is scaled from its 64px width.
    let scale = skin.width() as f32 / 64.0;
    let inset = ((size as f32) / 18.0).round() as u32;
    let inner = size.saturating_sub(inset.saturating_mul(2)).max(1);

    let face = Layer {
        region: (8.0, 8.0),
        origin: inset,
        side: inner,
    };
    let hat = Layer {
        region: (40.0, 8.0),
        origin: 0,
        side: size,
    };

    let mut pixels = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let mut pixel = [0f32; 4];
            if x >= inset
                && x < size.saturating_sub(inset)
                && y >= inset
                && y < size.saturating_sub(inset)
                && let Some(sample) = face.sample(skin, scale, x, y)
            {
                pixel = to_float(sample);
            }
            if let Some(sample) = hat.sample(skin, scale, x, y) {
                pixel = over(to_float(sample), pixel);
            }
            let index = ((y * size + x) * 4) as usize;
            pixels[index..index + 4].copy_from_slice(&to_bytes(pixel));
        }
    }

    pixels
}

/// One draw layer: the source region in skin pixels, and where the destination
/// square sits in the image.
struct Layer {
    region: (f32, f32),
    origin: u32,
    side: u32,
}

impl Layer {
    fn sample(
        &self,
        skin: &image::RgbaImage,
        scale: f32,
        dest_x: u32,
        dest_y: u32,
    ) -> Option<[u8; 4]> {
        let local =
            |dest: u32| (dest as f32 + 0.5 - self.origin as f32) * (8.0 * scale) / self.side as f32;
        let source_x = (self.region.0 * scale + local(dest_x)).floor();
        let source_y = (self.region.1 * scale + local(dest_y)).floor();
        if source_x < 0.0 || source_y < 0.0 {
            return None;
        }
        let (source_x, source_y) = (source_x as u32, source_y as u32);

        (source_x < skin.width() && source_y < skin.height())
            .then(|| skin.get_pixel(source_x, source_y).0)
    }
}

fn to_float(pixel: [u8; 4]) -> [f32; 4] {
    pixel.map(|channel| channel as f32 / 255.0)
}

fn to_bytes(pixel: [f32; 4]) -> [u8; 4] {
    pixel.map(|channel| (channel * 255.0).round().clamp(0.0, 255.0) as u8)
}

/// Source-over compositing, the blend the hat layer is drawn with.
fn over(source: [f32; 4], destination: [f32; 4]) -> [f32; 4] {
    let alpha = source[3] + destination[3] * (1.0 - source[3]);
    if alpha <= 0.0 {
        return [0.0; 4];
    }
    let channel = |index: usize| {
        (source[index] * source[3] + destination[index] * destination[3] * (1.0 - source[3]))
            / alpha
    };

    [channel(0), channel(1), channel(2), alpha]
}

/// One bundled default skin: the texture, and the two names a surface may ask for
/// it by.
struct DefaultSkin {
    texture_name: &'static str,
    model_type: &'static str,
    texture: &'static [u8],
}

/// Slim models first, then wide, each in the same order; [`default_skin`] indexes
/// into this, so it must not be sorted.
const DEFAULT_SKINS: [DefaultSkin; 18] = [
    DefaultSkin {
        texture_name: "alex",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_ALEX,
    },
    DefaultSkin {
        texture_name: "ari",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_ARI,
    },
    DefaultSkin {
        texture_name: "efe",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_EFE,
    },
    DefaultSkin {
        texture_name: "kai",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_KAI,
    },
    DefaultSkin {
        texture_name: "makena",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_MAKENA,
    },
    DefaultSkin {
        texture_name: "noor",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_NOOR,
    },
    DefaultSkin {
        texture_name: "steve",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_STEVE,
    },
    DefaultSkin {
        texture_name: "sunny",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_SUNNY,
    },
    DefaultSkin {
        texture_name: "zuri",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_ZURI,
    },
    DefaultSkin {
        texture_name: "alex",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_ALEX,
    },
    DefaultSkin {
        texture_name: "ari",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_ARI,
    },
    DefaultSkin {
        texture_name: "efe",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_EFE,
    },
    DefaultSkin {
        texture_name: "kai",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_KAI,
    },
    DefaultSkin {
        texture_name: "makena",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_MAKENA,
    },
    DefaultSkin {
        texture_name: "noor",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_NOOR,
    },
    DefaultSkin {
        texture_name: "steve",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_STEVE,
    },
    DefaultSkin {
        texture_name: "sunny",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_SUNNY,
    },
    DefaultSkin {
        texture_name: "zuri",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_ZURI,
    },
];

/// The default skin a UUID picks, hashed the way Java's `UUID.hashCode()` does.
/// `None` for a UUID that does not parse.
fn default_skin(uuid: &str) -> Option<&'static DefaultSkin> {
    let hash = uuid_hash_code(uuid)?;

    Some(&DEFAULT_SKINS[hash.rem_euclid(DEFAULT_SKINS.len() as i32) as usize])
}

/// Java's `UUID.hashCode()`, accepting both the hyphenated and plain forms.
fn uuid_hash_code(uuid: &str) -> Option<i32> {
    let hex: String = uuid.chars().filter(|character| *character != '-').collect();
    if hex.len() != 32 || !hex.chars().all(|character| character.is_ascii_hexdigit()) {
        return None;
    }
    let most_significant = u64::from_str_radix(&hex[..16], 16).ok()?;
    let least_significant = u64::from_str_radix(&hex[16..], 16).ok()?;
    let hilo = most_significant ^ least_significant;

    Some(((hilo >> 32) as u32 ^ hilo as u32) as i32)
}

/// Pixels per skin pixel in a rendered cape; a cape face is 16×32 skin pixels,
/// which the picker draws at 40×68.
const CAPE_UNIT: u32 = 4;

/// The front face of the cape texture at `url`, ready for the picker.
pub(crate) fn cape_front(url: &str) -> Option<Handle> {
    let texture = decode_skin_url(url)?;

    cape_image(&texture)
}

/// The cape's front face, `10*UNIT` by `17*UNIT`, or `None` for a texture that is
/// not a 2:1, 64px-wide cape sheet.
fn cape_image(cape: &image::RgbaImage) -> Option<Handle> {
    let width = cape.width();
    // A cape texture is 64x32 or a multiple, and its face starts at (1, 0).
    if width == 0 || !width.is_multiple_of(64) || width != cape.height() * 2 {
        return None;
    }

    let (out_w, out_h) = (10 * CAPE_UNIT, 17 * CAPE_UNIT);
    let mut buffer = vec![0u8; (out_w * out_h * 4) as usize];
    let scale = width as f32 / 64.0;

    blit(
        &mut buffer,
        out_w,
        out_h,
        cape,
        scale,
        1,
        0,
        10,
        17,
        0,
        0,
        out_w,
        out_h,
    );

    Some(Handle::from_rgba(out_w, out_h, buffer))
}

/// Nearest-neighbour blit of a source region into a destination rectangle,
/// source-over onto whatever is already there.
#[allow(clippy::too_many_arguments)]
fn blit(
    dst: &mut [u8],
    dst_w: u32,
    dst_h: u32,
    src: &image::RgbaImage,
    scale: f32,
    src_x: u32,
    src_y: u32,
    src_w: u32,
    src_h: u32,
    dst_x: u32,
    dst_y: u32,
    dst_w_box: u32,
    dst_h_box: u32,
) {
    for y in 0..dst_h_box {
        for x in 0..dst_w_box {
            let sample_x = (src_x as f32 * scale
                + (x as f32 + 0.5) * (src_w as f32 * scale / dst_w_box as f32))
                .floor() as i64;
            let sample_y = (src_y as f32 * scale
                + (y as f32 + 0.5) * (src_h as f32 * scale / dst_h_box as f32))
                .floor() as i64;
            if sample_x < 0 || sample_y < 0 {
                continue;
            }
            let (sample_x, sample_y) = (sample_x as u32, sample_y as u32);
            if sample_x >= src.width() || sample_y >= src.height() {
                continue;
            }
            let source = src.get_pixel(sample_x, sample_y).0;
            if source[3] == 0 {
                continue;
            }
            let (dx, dy) = (dst_x + x, dst_y + y);
            if dx >= dst_w || dy >= dst_h {
                continue;
            }
            let index = ((dy * dst_w + dx) * 4) as usize;
            let destination = [dst[index], dst[index + 1], dst[index + 2], dst[index + 3]];
            dst[index..index + 4].copy_from_slice(&blit_over(source, destination));
        }
    }
}

/// One texel over another, in straight alpha.
fn blit_over(source: [u8; 4], destination: [u8; 4]) -> [u8; 4] {
    let channel = |index: usize| source[index] as f32 / 255.0;
    let alpha_s = channel(3);
    let alpha_d = destination[3] as f32 / 255.0;
    let alpha = alpha_s + alpha_d * (1.0 - alpha_s);
    if alpha <= 0.0 {
        return [0; 4];
    }
    let mix = |index: usize| {
        let value = (channel(index) * alpha_s
            + (destination[index] as f32 / 255.0) * alpha_d * (1.0 - alpha_s))
            / alpha;
        (value * 255.0).round().clamp(0.0, 255.0) as u8
    };
    [mix(0), mix(1), mix(2), (alpha * 255.0).round() as u8]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opaque_skin() -> image::RgbaImage {
        image::RgbaImage::from_pixel(64, 64, image::Rgba([255, 0, 0, 255]))
    }

    fn data_url(bytes: &[u8]) -> String {
        format!(
            "data:image/png;base64,{}",
            general_purpose::STANDARD.encode(bytes)
        )
    }

    #[test]
    fn the_head_is_a_square_of_the_skin_it_was_cut_from() {
        let pixels = head_pixels(&opaque_skin(), CHIP_SIZE);

        assert_eq!(pixels.len(), (CHIP_SIZE * CHIP_SIZE * 4) as usize);
        assert!(
            pixels
                .as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| *pixel == [255, 0, 0, 255]),
            "every pixel is the skin's own"
        );
    }

    #[test]
    fn a_skin_smaller_than_the_margin_still_draws_a_head() {
        let pixels = head_pixels(&opaque_skin(), 1);

        assert_eq!(pixels.len(), 4);
    }

    #[test]
    fn the_logged_out_head_is_the_bundled_steve_desaturated() {
        let pixels = default_skin_pixels("steve", "wide", ROW_SIZE).expect("the bundled skin");
        let logged_out = grayscale(&pixels);

        assert_eq!(logged_out.len(), pixels.len());
        assert!(
            logged_out
                .as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| pixel[0] == pixel[1] && pixel[1] == pixel[2]),
            "every pixel is grey"
        );
        assert!(
            logged_out
                .as_chunks::<4>()
                .0
                .iter()
                .zip(pixels.as_chunks::<4>().0)
                .all(|(grey, before)| grey[3] == before[3]),
            "the filter leaves the alpha alone"
        );
    }

    #[test]
    fn an_account_without_a_skin_draws_the_default_its_uuid_picks() {
        let uuid = "8f1e0a1f-0dcb-4f5b-9f1a-2b9a1c2d3e4f";
        let picked = default_skin(uuid).expect("the UUID picks a skin");

        assert_eq!(
            skin_pixels(None, uuid, ROW_SIZE),
            Some(head_pixels(
                &decode(picked.texture).expect("the bundled texture"),
                ROW_SIZE
            )),
            "an account with no skin is drawn as its UUID's default"
        );
        assert!(head(None, uuid, ROW_SIZE).is_some());
        assert!(unlogged_head(ROW_SIZE).is_some());
    }

    #[test]
    fn a_stored_skin_is_decoded_from_its_data_url() {
        let skin = image::DynamicImage::ImageRgba8(opaque_skin());
        let mut png = std::io::Cursor::new(Vec::new());
        skin.write_to(&mut png, image::ImageFormat::Png)
            .expect("the skin encodes");
        let url = data_url(png.get_ref());

        assert_eq!(
            skin_pixels(Some(&url), "", ROW_SIZE)
                .expect("the head of the stored skin")
                .as_chunks::<4>()
                .0
                .first(),
            Some(&[255, 0, 0, 255]),
            "the skin's own colour is what is drawn"
        );
        assert!(decode_skin_url("https://example.invalid/skin.png").is_none());
    }

    #[test]
    fn the_default_skin_is_picked_by_java_hash_code() {
        let uuid = "8f1e0a1f-0dcb-4f5b-9f1a-2b9a1c2d3e4f";
        let plain = uuid.replace('-', "");

        assert_eq!(
            default_skin(uuid).map(|skin| skin.texture_name),
            default_skin(&plain).map(|skin| skin.texture_name),
        );
        assert!(default_skin("not-a-uuid").is_none());
        assert_eq!(DEFAULT_SKINS.len(), 18, "nine textures, two model types");
    }

    #[test]
    fn a_cape_sheet_is_cut_to_its_front_face() {
        let sheet = image::RgbaImage::from_pixel(64, 32, image::Rgba([255, 0, 0, 255]));
        assert!(cape_image(&sheet).is_some());
    }

    #[test]
    fn a_texture_that_is_not_a_cape_sheet_is_refused() {
        let square = image::RgbaImage::from_pixel(64, 64, image::Rgba([0, 0, 0, 255]));
        assert!(cape_image(&square).is_none());
    }
}
