// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The 26 Catppuccin colors, one `Palette` per flavor.
//!
//! Extracted from `ui/graphics/theme.slint`, which is the source these were
//! taken from, so the order and the names are that struct's.

use iced::Color;

/// A Catppuccin flavor: the 26 named colors `CatppuccinPalette` declares.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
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
    pub text: Color,
    pub subtext1: Color,
    pub subtext0: Color,
    pub overlay2: Color,
    pub overlay1: Color,
    pub overlay0: Color,
    pub surface2: Color,
    pub surface1: Color,
    pub surface0: Color,
    pub base: Color,
    pub mantle: Color,
    pub crust: Color,
}

/// The `latte` flavor.
pub const LATTE: Palette = Palette {
    rosewater: rgb(0xdc8a78),
    flamingo: rgb(0xdd7878),
    pink: rgb(0xea76cb),
    mauve: rgb(0x8839ef),
    red: rgb(0xd20f39),
    maroon: rgb(0xe64553),
    peach: rgb(0xfe640b),
    yellow: rgb(0xdf8e1d),
    green: rgb(0x40a02b),
    teal: rgb(0x179299),
    sky: rgb(0x04a5e5),
    sapphire: rgb(0x209fb5),
    blue: rgb(0x1e66f5),
    lavender: rgb(0x7287fd),
    text: rgb(0x000000),
    subtext1: rgb(0x5c5f77),
    subtext0: rgb(0x6c6f85),
    overlay2: rgb(0x7c7f93),
    overlay1: rgb(0x8c8fa1),
    overlay0: rgb(0x9ca0b0),
    surface2: rgb(0xacb0be),
    surface1: rgb(0xbcc0cc),
    surface0: rgb(0xccd0da),
    base: rgb(0xeff1f5),
    mantle: rgb(0xe6e9ef),
    crust: rgb(0xdce0e8),
};

/// The `frappe` flavor.
pub const FRAPPE: Palette = Palette {
    rosewater: rgb(0xf2d5cf),
    flamingo: rgb(0xeebebe),
    pink: rgb(0xf4b8e4),
    mauve: rgb(0xca9ee6),
    red: rgb(0xe78284),
    maroon: rgb(0xea999c),
    peach: rgb(0xef9f76),
    yellow: rgb(0xe5c890),
    green: rgb(0xa6d189),
    teal: rgb(0x81c8be),
    sky: rgb(0x99d1db),
    sapphire: rgb(0x85c1dc),
    blue: rgb(0x8caaee),
    lavender: rgb(0xbabbf1),
    text: rgb(0xc6d0f5),
    subtext1: rgb(0xb5bfe2),
    subtext0: rgb(0xa5adce),
    overlay2: rgb(0x949cbb),
    overlay1: rgb(0x838ba7),
    overlay0: rgb(0x737994),
    surface2: rgb(0x626880),
    surface1: rgb(0x51576d),
    surface0: rgb(0x414559),
    base: rgb(0x303446),
    mantle: rgb(0x292c3c),
    crust: rgb(0x232634),
};

/// The `macchiato` flavor.
pub const MACCHIATO: Palette = Palette {
    rosewater: rgb(0xf4dbd6),
    flamingo: rgb(0xf0c6c6),
    pink: rgb(0xf5bde6),
    mauve: rgb(0xc6a0f6),
    red: rgb(0xed8796),
    maroon: rgb(0xee99a0),
    peach: rgb(0xf5a97f),
    yellow: rgb(0xeed49f),
    green: rgb(0xa6da95),
    teal: rgb(0x8bd5ca),
    sky: rgb(0x91d7e3),
    sapphire: rgb(0x7dc4e4),
    blue: rgb(0x8aadf4),
    lavender: rgb(0xb7bdf8),
    text: rgb(0xcad3f5),
    subtext1: rgb(0xb8c0e0),
    subtext0: rgb(0xa5adcb),
    overlay2: rgb(0x939ab7),
    overlay1: rgb(0x8087a2),
    overlay0: rgb(0x6e738d),
    surface2: rgb(0x5b6078),
    surface1: rgb(0x494d64),
    surface0: rgb(0x363a4f),
    base: rgb(0x24273a),
    mantle: rgb(0x1e2030),
    crust: rgb(0x181926),
};

/// The `mocha` flavor.
pub const MOCHA: Palette = Palette {
    rosewater: rgb(0xf5e0dc),
    flamingo: rgb(0xf2cdcd),
    pink: rgb(0xf5c2e7),
    mauve: rgb(0xcba6f7),
    red: rgb(0xf38ba8),
    maroon: rgb(0xeba0ac),
    peach: rgb(0xfab387),
    yellow: rgb(0xf9e2af),
    green: rgb(0xa6e3a1),
    teal: rgb(0x94e2d5),
    sky: rgb(0x89dceb),
    sapphire: rgb(0x74c7ec),
    blue: rgb(0x89b4fa),
    lavender: rgb(0xb4befe),
    text: rgb(0xcdd6f4),
    subtext1: rgb(0xbac2de),
    subtext0: rgb(0xa6adc8),
    overlay2: rgb(0x9399b2),
    overlay1: rgb(0x7f849c),
    overlay0: rgb(0x6c7086),
    surface2: rgb(0x585b70),
    surface1: rgb(0x45475a),
    surface0: rgb(0x313244),
    base: rgb(0x1e1e2e),
    mantle: rgb(0x181825),
    crust: rgb(0x11111b),
};

/// `Color` from a `0xRRGGBB` literal, usable in a `const`.
const fn rgb(hex: u32) -> Color {
    Color {
        r: ((hex >> 16) & 0xff) as f32 / 255.0,
        g: ((hex >> 8) & 0xff) as f32 / 255.0,
        b: (hex & 0xff) as f32 / 255.0,
        a: 1.0,
    }
}
