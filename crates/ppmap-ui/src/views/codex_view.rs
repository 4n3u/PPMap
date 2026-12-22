use crate::app::PpMapApp;
use crate::components::{
    ButtonVariant, Tone, action_button, badge, callout, card, chip, content_placeholder,
    render_stars,
};
use crate::i18n::ui_strings;
use crate::theme::{font, radius, space};
use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, img, px, rgb,
};

pub fn render_codex_view(app: &mut PpMapApp, window: &Window, cx: &mut Context<PpMapApp>) -> impl IntoElement {
    let tokens = app.tokens(window);
    let locale = app.locale();
    let s = ui_strings(locale);

    let critters = app
        .miracle_index
        .as_ref()
        .map(|i| i.critters.clone())
        .unwrap_or_default();

    let unlocked_count = critters
        .iter()
        .filter(|e| e.config_id().and_then(|c| app.codex.get(&c)).copied().unwrap_or(0) > 0)
        .count();
    let locked_count = critters.len().saturating_sub(unlocked_count);

    let filtered: Vec<_> = critters
        .iter()
        .filter(|e| {
            let stars = e
                .config_id()
                .and_then(|c| app.codex.get(&c))
                .copied()
                .unwrap_or(0);
            if app.codex_only_unlocked && stars == 0 {
                return false;
            }
            if app.codex_only_locked && stars > 0 {
                return false;
            }
            if let Some(ref cat) = app.codex_category
                && e.category.as_deref() != Some(cat.as_str())
            {
                return false;
            }
            if !app.codex_query.is_empty() {
                let name = e.name.resolve(locale).to_ascii_lowercase();
                if !name.contains(&app.codex_query.to_ascii_lowercase()) {
                    return false;
                }
            }
            true
        })
        .collect();

    let header = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(space::X2))
        .p(px(space::X3))
        .rounded(px(radius::R3))
        .bg(tokens.bg_layer_default)
        .border_1()
        .border_color(tokens.stroke_neutral_subtle)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(space::X2))
                .child(
                    div()
                        .text_size(px(font::T5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(tokens.fg_neutral)
                        .child(s.tab_codex),
                )
                .child(badge(
                    format!("{unlocked_count} / {}", critters.len()),
                    Tone::Positive,
                    &tokens,
                )),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(space::X2))
                .child(
                    chip(
                        "cx-all",
                        format!("{} ({})", s.all, critters.len()),
                        !app.codex_only_unlocked && !app.codex_only_locked,
                        &tokens,
                    )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.codex_only_unlocked = false;
                            this.codex_only_locked = false;
                            cx.notify();
                        })),
                )
                .child(
                    chip(
                        "cx-unl",
                        format!("{} ({unlocked_count})", s.unlocked),
                        app.codex_only_unlocked,
                        &tokens,
                    )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.codex_only_unlocked = true;
                            this.codex_only_locked = false;
                            cx.notify();
                        })),
                )
                .child(
                    chip(
                        "cx-lock",
                        format!("{} ({locked_count})", s.locked),
                        app.codex_only_locked,
                        &tokens,
                    )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.codex_only_unlocked = false;
                            this.codex_only_locked = true;
                            cx.notify();
                        })),
                )
                .child(
                    action_button(
                        "btn-codex-capture",
                        if app.capturing { s.capturing } else { s.capture_codex },
                        ButtonVariant::BrandSolid,
                        &tokens,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.trigger_codex_capture(cx))),
                )
                .child(
                    action_button("btn-codex-clear", s.clear_codex_cache, ButtonVariant::CriticalWeak, &tokens)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.show_clear_codex_dialog = true;
                            cx.notify();
                        })),
                ),
        );

    let mut grid = div()
        .id("codex-grid")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_wrap()
        .gap(px(space::X2_5));

    for entry in filtered {
        let name = entry.name.resolve(locale).to_string();
        let stars = entry
            .config_id()
            .and_then(|c| app.codex.get(&c))
            .copied()
            .unwrap_or(0);
        let habitat = entry.habitat.clone().unwrap_or_default();
        let icon_url = entry.icon.clone();
        if let Some(ref url) = icon_url {
            app.request_icon(url.clone(), cx);
        }

        let icon_el = if let Some(ref url) = icon_url
            && let Some(ri) = app.render_images.get(url)
        {
            let image = img(ri.clone())
                .w(px(44.0))
                .h(px(44.0))
                .rounded(px(radius::R2));
            match entry.rarity_stars() {
                Some(2) => div()
                    .w(px(44.0))
                    .h(px(44.0))
                    .rounded(px(radius::R2))
                    .bg(rgb(0x9f85a5))
                    .overflow_hidden()
                    .child(image)
                    .into_any_element(),
                Some(3) => div()
                    .w(px(44.0))
                    .h(px(44.0))
                    .rounded(px(radius::R2))
                    .bg(rgb(0xd3a63c))
                    .overflow_hidden()
                    .child(image)
                    .into_any_element(),
                _ => image.into_any_element(),
            }
        } else {
            let initial = name.chars().next().unwrap_or('?').to_string();
            content_placeholder(44.0, initial, &tokens).into_any_element()
        };

        grid = grid.child(
            card(&tokens)
                .w(px(210.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(space::X2))
                        .child(icon_el)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(px(font::T3))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(tokens.fg_neutral)
                                        .truncate()
                                        .child(name),
                                )
                                .child(render_stars(stars, &tokens)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(badge(
                            if stars > 0 { s.unlocked } else { s.locked },
                            if stars > 0 { Tone::Positive } else { Tone::Neutral },
                            &tokens,
                        ))
                        .child(
                            div()
                                .text_size(px(font::T1))
                                .text_color(tokens.fg_neutral_subtle)
                                .truncate()
                                .child(habitat),
                        ),
                ),
        );
    }

    let mut root = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap(px(space::X3))
        .child(header);

    if app.miracle_index.is_none() {
        root = root.child(callout(s.api_loading, Tone::Informative, &tokens));
    }

    if app.show_clear_codex_dialog {
        root = root.child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .p(px(space::X3))
                .rounded(px(radius::R3))
                .bg(tokens.bg_critical_weak)
                .child(
                    div()
                        .text_size(px(font::T3))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(tokens.fg_critical_contrast)
                        .child(format!("{}?", s.clear_codex_cache)),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(space::X2))
                        .child(
                            action_button("cx-cancel", s.cancel, ButtonVariant::NeutralWeak, &tokens)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.show_clear_codex_dialog = false;
                                    cx.notify();
                                })),
                        )
                        .child(
                            action_button("cx-confirm", s.confirm, ButtonVariant::CriticalWeak, &tokens)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.clear_codex_data();
                                    this.show_clear_codex_dialog = false;
                                    cx.notify();
                                })),
                        ),
                ),
        );
    }

    root.child(grid)
}
