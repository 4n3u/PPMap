use gpui::{Hsla, WindowAppearance, rgb, rgba};
use ppmap_core::ThemeMode;

/// SEED Design System semantic tokens derived directly from
/// https://seed-design.io/llms/foundations/design-token/reference.txt
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct SeedTokens {
    pub mode: ThemeMode,
    // Surfaces (Background)
    pub bg_layer_basement: Hsla,
    pub bg_layer_default: Hsla,
    pub bg_layer_default_pressed: Hsla,
    pub bg_layer_floating: Hsla,
    pub bg_layer_floating_pressed: Hsla,
    pub bg_neutral_weak: Hsla,
    pub bg_neutral_weak_pressed: Hsla,
    pub bg_neutral_muted: Hsla,
    pub bg_neutral_solid: Hsla,
    pub bg_neutral_solid_pressed: Hsla,
    pub bg_brand_solid: Hsla,
    pub bg_brand_solid_pressed: Hsla,
    pub bg_brand_weak: Hsla,
    pub bg_brand_weak_pressed: Hsla,
    pub bg_positive_weak: Hsla,
    pub bg_positive_solid: Hsla,
    pub bg_warning_weak: Hsla,
    pub bg_critical_weak: Hsla,
    pub bg_critical_solid: Hsla,
    pub bg_informative_weak: Hsla,
    pub bg_disabled: Hsla,

    // Foreground (Text / Icons)
    pub fg_neutral: Hsla,
    pub fg_neutral_muted: Hsla,
    pub fg_neutral_subtle: Hsla,
    pub fg_neutral_inverted: Hsla,
    pub fg_placeholder: Hsla,
    pub fg_disabled: Hsla,
    pub fg_brand: Hsla,
    pub fg_brand_contrast: Hsla,
    pub fg_positive: Hsla,
    pub fg_positive_contrast: Hsla,
    pub fg_warning: Hsla,
    pub fg_warning_contrast: Hsla,
    pub fg_critical: Hsla,
    pub fg_critical_contrast: Hsla,
    pub fg_informative: Hsla,
    pub fg_informative_contrast: Hsla,

    // Stroke (Borders / Dividers)
    pub stroke_neutral_muted: Hsla,
    pub stroke_neutral_subtle: Hsla,
    pub stroke_brand_weak: Hsla,
    pub stroke_brand_solid: Hsla,
    pub stroke_focus_ring: Hsla,
    pub stroke_positive_solid: Hsla,
    pub stroke_warning_solid: Hsla,
    pub stroke_critical_solid: Hsla,
}

fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

fn ca(hex: u32) -> Hsla {
    rgba(hex).into()
}

impl SeedTokens {
    pub fn for_mode(mode: ThemeMode, system_appearance: WindowAppearance) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark => Self::dark(),
            ThemeMode::System => match system_appearance {
                WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::dark(),
                _ => Self::light(),
            },
        }
    }

    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            bg_layer_basement: c(0xf3f4f5),
            bg_layer_default: c(0xffffff),
            bg_layer_default_pressed: c(0xf7f8f9),
            bg_layer_floating: c(0xffffff),
            bg_layer_floating_pressed: c(0xf7f8f9),
            bg_neutral_weak: c(0xf3f4f5),
            bg_neutral_weak_pressed: c(0xeeeff1),
            bg_neutral_muted: c(0xf7f8f9),
            bg_neutral_solid: c(0x2a3038),
            bg_neutral_solid_pressed: c(0x555d6d),
            bg_brand_solid: c(0xff6600),
            bg_brand_solid_pressed: c(0xe14d00),
            bg_brand_weak: c(0xfff2ec),
            bg_brand_weak_pressed: c(0xffe8db),
            bg_positive_weak: c(0xedfaf6),
            bg_positive_solid: c(0x079171),
            bg_warning_weak: c(0xfff7de),
            bg_critical_weak: c(0xfdf0f0),
            bg_critical_solid: c(0xfa342c),
            bg_informative_weak: c(0xeff6ff),
            bg_disabled: c(0xf3f4f5),

            fg_neutral: c(0x1a1c20),
            fg_neutral_muted: c(0x555d6d),
            fg_neutral_subtle: c(0x868b94),
            fg_neutral_inverted: c(0xffffff),
            fg_placeholder: c(0xb0b3ba),
            fg_disabled: c(0xd1d3d8),
            fg_brand: c(0xff6600),
            fg_brand_contrast: c(0xe14d00),
            fg_positive: c(0x079171),
            fg_positive_contrast: c(0x075445),
            fg_warning: c(0x9b7821),
            fg_warning_contrast: c(0x4f3e1f),
            fg_critical: c(0xfa342c),
            fg_critical_contrast: c(0x921708),
            fg_informative: c(0x217cf9),
            fg_informative_contrast: c(0x0b4596),

            stroke_neutral_muted: ca(0x05102b2f),
            stroke_neutral_subtle: ca(0x000f2d11),
            stroke_brand_weak: c(0xffd5c0),
            stroke_brand_solid: c(0xe14d00),
            stroke_focus_ring: c(0x5e98fe),
            stroke_positive_solid: c(0x079171),
            stroke_warning_solid: c(0x9b7821),
            stroke_critical_solid: c(0xfa342c),
        }
    }

    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            bg_layer_basement: c(0x000000),
            bg_layer_default: c(0x16171b),
            bg_layer_default_pressed: c(0x2b2e35),
            bg_layer_floating: c(0x1d2025),
            bg_layer_floating_pressed: c(0x2b2e35),
            bg_neutral_weak: c(0x2b2e35),
            bg_neutral_weak_pressed: c(0x393d46),
            bg_neutral_muted: c(0x1d2025),
            bg_neutral_solid: c(0xf3f4f5),
            bg_neutral_solid_pressed: c(0xdcdee3),
            bg_brand_solid: c(0xff6600),
            bg_brand_solid_pressed: c(0xff9e65),
            bg_brand_weak: c(0x31241f),
            bg_brand_weak_pressed: c(0x4b291c),
            bg_positive_weak: c(0x202926),
            bg_positive_solid: c(0x22b27f),
            bg_warning_weak: c(0x302819),
            bg_critical_weak: c(0x322323),
            bg_critical_solid: c(0xff6e60),
            bg_informative_weak: c(0x202742),
            bg_disabled: c(0x2b2e35),

            fg_neutral: c(0xf3f4f5),
            fg_neutral_muted: c(0xdcdee3),
            fg_neutral_subtle: c(0xb0b3ba),
            fg_neutral_inverted: c(0x16171b),
            fg_placeholder: c(0x868b94),
            fg_disabled: c(0x5b606a),
            fg_brand: c(0xff6600),
            fg_brand_contrast: c(0xff9e65),
            fg_positive: c(0x22b27f),
            fg_positive_contrast: c(0x93e5c0),
            fg_warning: c(0xca901c),
            fg_warning_contrast: c(0xe5d49b),
            fg_critical: c(0xff6e60),
            fg_critical_contrast: c(0xf8c5c3),
            fg_informative: c(0x41a2f9),
            fg_informative_contrast: c(0xb9d7fb),

            stroke_neutral_muted: ca(0xdbe7ff2a),
            stroke_neutral_subtle: ca(0xcfddff1c),
            stroke_brand_weak: c(0x6b311c),
            stroke_brand_solid: c(0xff6600),
            stroke_focus_ring: c(0x1e82eb),
            stroke_positive_solid: c(0x22b27f),
            stroke_warning_solid: c(0xca901c),
            stroke_critical_solid: c(0xff6e60),
        }
    }
}

/// SEED spacing tokens (px)
#[allow(dead_code)]
pub mod space {
    pub const X0_5: f32 = 2.0;
    pub const X1: f32 = 4.0;
    pub const X1_5: f32 = 6.0;
    pub const X2: f32 = 8.0; // between-chips
    pub const X2_5: f32 = 10.0;
    pub const X3: f32 = 12.0; // component-default
    pub const X4: f32 = 16.0; // global-gutter
    pub const X5: f32 = 20.0;
    pub const X6: f32 = 24.0;
    pub const X8: f32 = 32.0;
}

/// SEED radius tokens (px)
#[allow(dead_code)]
pub mod radius {
    pub const R1: f32 = 4.0;
    pub const R1_5: f32 = 6.0;
    pub const R2: f32 = 8.0;
    pub const R2_5: f32 = 10.0;
    pub const R3: f32 = 12.0;
    pub const R4: f32 = 16.0;
    pub const R5: f32 = 20.0;
    pub const FULL: f32 = 9999.0;
}

/// SEED static font size scale (px)
#[allow(dead_code)]
pub mod font {
    pub const T1: f32 = 11.0;
    pub const T2: f32 = 12.0;
    pub const T3: f32 = 13.0;
    pub const T4: f32 = 14.0;
    pub const T5: f32 = 16.0;
    pub const T6: f32 = 18.0;
    pub const T7: f32 = 20.0;
    pub const T9: f32 = 24.0;
}
