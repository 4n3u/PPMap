pub mod search_input;

pub use search_input::SearchInput;

use crate::theme::{SeedTokens, font, radius, space};
use gpui::{
    AnyElement, Div, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    SharedString, Stateful, StatefulInteractiveElement, Styled, div, px,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    BrandSolid,
    NeutralWeak,
    CriticalWeak,
    Ghost,
}

pub fn action_button(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    tokens: &SeedTokens,
) -> Stateful<Div> {
    let (bg, bg_hover, fg, border) = match variant {
        ButtonVariant::BrandSolid => (
            tokens.bg_brand_solid,
            tokens.bg_brand_solid_pressed,
            gpui::white(),
            None,
        ),
        ButtonVariant::NeutralWeak => (
            tokens.bg_neutral_weak,
            tokens.bg_neutral_weak_pressed,
            tokens.fg_neutral,
            Some(tokens.stroke_neutral_subtle),
        ),
        ButtonVariant::CriticalWeak => (
            tokens.bg_critical_weak,
            tokens.bg_critical_weak,
            tokens.fg_critical_contrast,
            None,
        ),
        ButtonVariant::Ghost => (
            gpui::transparent_black(),
            tokens.bg_neutral_weak,
            tokens.fg_neutral_muted,
            None,
        ),
    };

    let mut el = div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .gap(px(space::X1_5))
        .px(px(space::X3))
        .py(px(space::X1_5))
        .rounded(px(radius::R2))
        .bg(bg)
        .text_color(fg)
        .text_size(px(font::T3))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(move |s| s.bg(bg_hover))
        .active(move |s| s.bg(bg_hover).opacity(0.92))
        .child(label.into());

    if let Some(bc) = border {
        el = el.border_1().border_color(bc);
    }
    el
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Brand,
    Positive,
    Warning,
    Critical,
    Informative,
}

impl Tone {
    pub fn colors(self, tokens: &SeedTokens) -> (Hsla, Hsla) {
        match self {
            Tone::Neutral => (tokens.bg_neutral_weak, tokens.fg_neutral_muted),
            Tone::Brand => (tokens.bg_brand_weak, tokens.fg_brand_contrast),
            Tone::Positive => (tokens.bg_positive_weak, tokens.fg_positive_contrast),
            Tone::Warning => (tokens.bg_warning_weak, tokens.fg_warning_contrast),
            Tone::Critical => (tokens.bg_critical_weak, tokens.fg_critical_contrast),
            Tone::Informative => (tokens.bg_informative_weak, tokens.fg_informative_contrast),
        }
    }
}

pub fn badge(label: impl Into<SharedString>, tone: Tone, tokens: &SeedTokens) -> Div {
    let (bg, fg) = tone.colors(tokens);
    div()
        .flex()
        .items_center()
        .gap(px(space::X1))
        .px(px(space::X2))
        .py(px(space::X0_5))
        .rounded(px(radius::FULL))
        .bg(bg)
        .text_color(fg)
        .text_size(px(font::T1))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label.into())
}

pub fn chip(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    active: bool,
    tokens: &SeedTokens,
) -> Stateful<Div> {
    let (bg, fg, border) = if active {
        (
            tokens.bg_brand_weak,
            tokens.fg_brand_contrast,
            tokens.stroke_brand_weak,
        )
    } else {
        (
            tokens.bg_neutral_weak,
            tokens.fg_neutral_muted,
            tokens.stroke_neutral_subtle,
        )
    };
    let hover_bg = if active {
        tokens.bg_brand_weak_pressed
    } else {
        tokens.bg_neutral_weak_pressed
    };
    div()
        .id(id.into())
        .flex()
        .items_center()
        .gap(px(space::X1))
        .px(px(space::X2_5))
        .py(px(space::X1))
        .rounded(px(radius::FULL))
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_color(fg)
        .text_size(px(font::T2))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .child(label.into())
}

pub fn callout(
    text: impl Into<SharedString>,
    tone: Tone,
    tokens: &SeedTokens,
) -> Div {
    let (bg, fg) = tone.colors(tokens);
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(space::X2))
        .px(px(space::X3))
        .py(px(space::X2))
        .rounded(px(radius::R2_5))
        .bg(bg)
        .text_color(fg)
        .text_size(px(font::T2))
        .child(text.into())
}

pub fn card(tokens: &SeedTokens) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(space::X2))
        .p(px(space::X3))
        .rounded(px(radius::R3))
        .bg(tokens.bg_layer_default)
        .border_1()
        .border_color(tokens.stroke_neutral_subtle)
}

pub fn card_header(title: impl Into<SharedString>, trailing: Option<AnyElement>, tokens: &SeedTokens) -> Div {
    let mut row = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(font::T3))
                .font_weight(FontWeight::BOLD)
                .text_color(tokens.fg_neutral)
                .child(title.into()),
        );
    if let Some(t) = trailing {
        row = row.child(t);
    }
    row
}

pub fn content_placeholder(size: f32, label: impl Into<SharedString>, tokens: &SeedTokens) -> Div {
    div()
        .w(px(size))
        .h(px(size))
        .rounded(px(radius::R2))
        .bg(tokens.bg_neutral_weak)
        .border_1()
        .border_color(tokens.stroke_neutral_subtle)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(font::T1))
        .font_weight(FontWeight::BOLD)
        .text_color(tokens.fg_neutral_subtle)
        .child(label.into())
}

pub fn segmented_item(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    active: bool,
    tokens: &SeedTokens,
) -> Stateful<Div> {
    let bg = if active {
        tokens.bg_layer_default
    } else {
        gpui::transparent_black()
    };
    let fg = if active {
        tokens.fg_neutral
    } else {
        tokens.fg_neutral_subtle
    };
    div()
        .id(id.into())
        .px(px(space::X2_5))
        .py(px(space::X1))
        .rounded(px(radius::R1_5))
        .bg(bg)
        .text_color(fg)
        .text_size(px(font::T2))
        .font_weight(if active {
            FontWeight::BOLD
        } else {
            FontWeight::MEDIUM
        })
        .cursor_pointer()
        .hover(|s| s.text_color(tokens.fg_neutral))
        .child(label.into())
}

pub fn segmented_shell(tokens: &SeedTokens) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(space::X0_5))
        .p(px(space::X0_5))
        .rounded(px(radius::R2))
        .bg(tokens.bg_neutral_weak)
        .border_1()
        .border_color(tokens.stroke_neutral_subtle)
}

pub fn render_stars(count: u8, tokens: &SeedTokens) -> impl IntoElement {
    let mut s = String::new();
    for i in 0..3 {
        s.push(if i < count { '★' } else { '☆' });
    }
    div()
        .text_size(px(font::T2))
        .text_color(if count > 0 {
            tokens.fg_warning
        } else {
            tokens.fg_disabled
        })
        .child(s)
}
