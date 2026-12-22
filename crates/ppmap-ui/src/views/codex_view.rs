use crate::app::{OmnidexCategory, PpMapApp};
use crate::components::{
    ButtonVariant, Tone, action_button, badge, callout, card, chip, content_placeholder,
    render_stars,
};
use crate::i18n::{UiStrings, ui_strings};
use crate::theme::{font, radius, space};
use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, img, px, rgb,
};
use ppmap_api::{MiracleEntry, MiracleIndex};

struct OmniCard {
    id: u32,
    category: OmnidexCategory,
    name: String,
    subtitle: String,
    icon_url: Option<String>,
    unlocked: bool,
    stars: u8,
    rarity_rank: Option<u8>,
}

fn category_from_detail_case(dc: u32) -> Option<OmnidexCategory> {
    match dc {
        1000 => Some(OmnidexCategory::Creatures),
        1001 => Some(OmnidexCategory::Furniture),
        1003 => Some(OmnidexCategory::Clothing),
        1004 => Some(OmnidexCategory::Cooking),
        1005..=1008 => Some(OmnidexCategory::Plants),
        1009 => Some(OmnidexCategory::Misc),
        _ => None,
    }
}

fn category_label<'a>(cat: OmnidexCategory, s: &'a UiStrings) -> &'a str {
    match cat {
        OmnidexCategory::All => s.all,
        OmnidexCategory::Furniture => s.omni_furniture,
        OmnidexCategory::Creatures => s.omni_creatures,
        OmnidexCategory::Cooking => s.omni_cooking,
        OmnidexCategory::Plants => s.omni_plants,
        OmnidexCategory::Clothing => s.omni_clothing,
        OmnidexCategory::Misc => s.omni_misc,
    }
}

fn lookup_entry_for_case<'a>(
    idx: &'a MiracleIndex,
    dc: u32,
    id: u32,
) -> Option<&'a MiracleEntry> {
    match dc {
        1000 => idx.lookup_kind_config("critter", id),
        1001 => idx.lookup_kind_config("furniture", id),
        1003 => idx.lookup_kind_config("clothing", id),
        1004 => idx.lookup_kind_config("recipe", id),
        1005..=1008 => idx
            .lookup_kind_config("crop", id)
            .or_else(|| idx.lookup_kind_config("forage", id)),
        1009 => idx
            .lookup_kind_config("forage", id)
            .or_else(|| idx.lookup_kind_config("item", id)),
        _ => None,
    }
    .or_else(|| idx.lookup_by_config(id))
}

fn is_cooking_recipe(r: &MiracleEntry) -> bool {
    r.icon
        .as_deref()
        .is_some_and(|u| u.to_ascii_lowercase().contains("_cook_"))
        || r.id.starts_with("recipe.201")
        || r.id.starts_with("recipe.204")
}

fn collect_cards(app: &PpMapApp, s: &UiStrings) -> Vec<OmniCard> {
    let locale = app.locale();
    let Some(ref idx) = app.miracle_index else {
        return Vec::new();
    };

    let mut out = Vec::new();
    if !app.omnidex.is_empty() {
        for (&id, entry) in &app.omnidex {
            let Some(cat) = category_from_detail_case(entry.detail_case) else {
                continue;
            };
            let Some(meta) = lookup_entry_for_case(idx, entry.detail_case, id) else {
                continue;
            };
            let stars = if cat == OmnidexCategory::Creatures {
                entry.stars.max(app.codex.get(&id).copied().unwrap_or(0))
            } else {
                0
            };
            let unlocked = entry.unlocked || stars > 0;
            let rarity_rank = if cat == OmnidexCategory::Creatures && meta.kind == "critter" {
                meta.rarity_stars()
            } else {
                None
            };
            let subtitle = if cat == OmnidexCategory::Creatures {
                meta.habitat
                    .clone()
                    .unwrap_or_else(|| category_label(cat, s).to_string())
            } else {
                category_label(cat, s).to_string()
            };
            out.push(OmniCard {
                id,
                category: cat,
                name: meta.name.resolve(locale).to_string(),
                subtitle,
                icon_url: MiracleIndex::entry_icon_url(meta),
                unlocked,
                stars,
                rarity_rank,
            });
        }
        out.sort_by_key(|c| (category_sort_rank(c.category), c.id));
        return out;
    }

    // Fallback before first capture: populate from MiracleParade catalog only.
    for meta in idx.entries_by_id.values() {
        let Some(id) = meta.config_id() else {
            continue;
        };
        let cat = match meta.kind.as_str() {
            "furniture" => OmnidexCategory::Furniture,
            "critter" => OmnidexCategory::Creatures,
            "recipe" if is_cooking_recipe(meta) => OmnidexCategory::Cooking,
            "crop" | "forage" => OmnidexCategory::Plants,
            "clothing" => OmnidexCategory::Clothing,
            _ => continue,
        };
        let stars = if cat == OmnidexCategory::Creatures {
            app.codex.get(&id).copied().unwrap_or(0)
        } else {
            0
        };
        let rarity_rank = if cat == OmnidexCategory::Creatures {
            meta.rarity_stars()
        } else {
            None
        };
        let subtitle = if cat == OmnidexCategory::Creatures {
            meta.habitat
                .clone()
                .unwrap_or_else(|| category_label(cat, s).to_string())
        } else {
            category_label(cat, s).to_string()
        };
        out.push(OmniCard {
            id,
            category: cat,
            name: meta.name.resolve(locale).to_string(),
            subtitle,
            icon_url: MiracleIndex::entry_icon_url(meta),
            unlocked: stars > 0,
            stars,
            rarity_rank,
        });
    }
    out.sort_by_key(|c| (category_sort_rank(c.category), c.id));
    out
}

fn category_sort_rank(cat: OmnidexCategory) -> u8 {
    match cat {
        OmnidexCategory::Furniture => 0,
        OmnidexCategory::Creatures => 1,
        OmnidexCategory::Cooking => 2,
        OmnidexCategory::Plants => 3,
        OmnidexCategory::Clothing => 4,
        OmnidexCategory::Misc => 5,
        OmnidexCategory::All => 6,
    }
}

pub fn render_codex_view(
    app: &mut PpMapApp,
    window: &Window,
    cx: &mut Context<PpMapApp>,
) -> impl IntoElement {
    let tokens = app.tokens(window);
    let locale = app.locale();
    let s = ui_strings(locale);

    let all_cards = collect_cards(app, s);

    let count_for = |cat: OmnidexCategory| -> (usize, usize) {
        let mut tot = 0usize;
        let mut unl = 0usize;
        for c in &all_cards {
            if cat == OmnidexCategory::All || c.category == cat {
                tot += 1;
                if c.unlocked {
                    unl += 1;
                }
            }
        }
        (unl, tot)
    };

    let (active_unlocked, active_total) = count_for(app.omnidex_category);
    let active_locked = active_total.saturating_sub(active_unlocked);

    let query = app.codex_query.to_ascii_lowercase();
    let tokens_copy = tokens;
    let ph = s.search_placeholder;
    app.codex_search.update(cx, |input, _| {
        input.set_tokens(tokens_copy);
        input.set_placeholder(ph);
    });
    let matching: Vec<&OmniCard> = all_cards
        .iter()
        .filter(|c| {
            if app.omnidex_category != OmnidexCategory::All && c.category != app.omnidex_category {
                return false;
            }
            if app.codex_only_unlocked && !c.unlocked {
                return false;
            }
            if app.codex_only_locked && c.unlocked {
                return false;
            }
            if !query.is_empty() && !c.name.to_ascii_lowercase().contains(&query) {
                return false;
            }
            true
        })
        .collect();

    let total_matching = matching.len();
    let visible = &matching[..total_matching.min(app.omnidex_limit)];
    let has_more = total_matching > visible.len();

    let cat_order = [
        OmnidexCategory::All,
        OmnidexCategory::Furniture,
        OmnidexCategory::Creatures,
        OmnidexCategory::Cooking,
        OmnidexCategory::Plants,
        OmnidexCategory::Clothing,
        OmnidexCategory::Misc,
    ];

    let mut cat_row = div().flex().flex_wrap().items_center().gap(px(space::X1_5));
    for (idx, &cat) in cat_order.iter().enumerate() {
        let (unl, tot) = count_for(cat);
        let label = format!("{} ({unl}/{tot})", category_label(cat, s));
        cat_row = cat_row.child(
            chip(format!("omni-cat-{idx}"), label, app.omnidex_category == cat, &tokens).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.omnidex_category = cat;
                    this.omnidex_limit = 240;
                    cx.notify();
                }),
            ),
        );
    }

    let header = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(space::X2))
        .p(px(space::X3))
        .rounded(px(radius::R3))
        .bg(tokens.bg_layer_default)
        .border_1()
        .border_color(tokens.stroke_neutral_subtle)
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(space::X2))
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
                            format!("{active_unlocked} / {active_total}"),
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
                                format!("{} ({active_total})", s.all),
                                !app.codex_only_unlocked && !app.codex_only_locked,
                                &tokens,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.codex_only_unlocked = false;
                                this.codex_only_locked = false;
                                this.omnidex_limit = 240;
                                cx.notify();
                            })),
                        )
                        .child(
                            chip(
                                "cx-unl",
                                format!("{} ({active_unlocked})", s.unlocked),
                                app.codex_only_unlocked,
                                &tokens,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.codex_only_unlocked = true;
                                this.codex_only_locked = false;
                                this.omnidex_limit = 240;
                                cx.notify();
                            })),
                        )
                        .child(
                            chip(
                                "cx-lock",
                                format!("{} ({active_locked})", s.locked),
                                app.codex_only_locked,
                                &tokens,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.codex_only_unlocked = false;
                                this.codex_only_locked = true;
                                this.omnidex_limit = 240;
                                cx.notify();
                            })),
                        ),
                ),
        )
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(space::X2))
                .child(cat_row.flex_1().min_w_0())
                .child(app.codex_search.clone()),
        );

    let mut cards = div()
        .w_full()
        .flex()
        .flex_wrap()
        .content_start()
        .items_start()
        .gap(px(space::X2_5));

    for entry in visible {
        if let Some(ref url) = entry.icon_url {
            app.request_icon(url.clone(), cx);
        }

        let icon_el = if let Some(ref url) = entry.icon_url
            && let Some(ri) = app.render_images.get(url)
        {
            let image = img(ri.clone())
                .w(px(44.0))
                .h(px(44.0))
                .rounded(px(radius::R2));
            match entry.rarity_rank {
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
            let initial = entry.name.chars().next().unwrap_or('?').to_string();
            content_placeholder(44.0, initial, &tokens).into_any_element()
        };

        let mut text_col = div()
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
                    .child(entry.name.clone()),
            );
        if entry.category == OmnidexCategory::Creatures {
            text_col = text_col.child(render_stars(entry.stars, &tokens));
        }

        cards = cards.child(
            card(&tokens)
                .w(px(210.0))
                .flex_none()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(space::X2))
                        .child(icon_el)
                        .child(text_col),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(badge(
                            if entry.unlocked { s.unlocked } else { s.locked },
                            if entry.unlocked {
                                Tone::Positive
                            } else {
                                Tone::Neutral
                            },
                            &tokens,
                        ))
                        .child(
                            div()
                                .text_size(px(font::T1))
                                .text_color(tokens.fg_neutral_subtle)
                                .truncate()
                                .child(entry.subtitle.clone()),
                        ),
                ),
        );
    }

    if has_more {
        let remaining = total_matching - visible.len();
        cards = cards.child(
            div()
                .w_full()
                .py(px(space::X2))
                .flex()
                .justify_center()
                .child(
                    action_button(
                        "omni-load-more",
                        format!("{} (+{})", s.load_more, remaining.min(240)),
                        ButtonVariant::NeutralWeak,
                        &tokens,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.omnidex_limit += 240;
                        cx.notify();
                    })),
                ),
        );
    }

    let grid = div()
        .id("codex-grid")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(cards);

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

    root.child(grid)
}
