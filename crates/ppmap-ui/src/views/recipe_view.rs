use crate::app::PpMapApp;
use crate::components::{Tone, badge, callout, card, chip, content_placeholder};
use crate::i18n::ui_strings;
use crate::theme::{font, radius, space};
use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, img, px,
};

pub fn render_recipe_view(app: &mut PpMapApp, window: &Window, cx: &mut Context<PpMapApp>) -> impl IntoElement {
    let tokens = app.tokens(window);
    let locale = app.locale();
    let s = ui_strings(locale);

    let recipes = app
        .miracle_index
        .as_ref()
        .map(|i| i.recipes.clone())
        .unwrap_or_default();

    let is_cooking_recipe = |r: &ppmap_api::MiracleEntry| -> bool {
        r.icon
            .as_deref()
            .is_some_and(|u| u.to_ascii_lowercase().contains("_cook_"))
            || r.id.starts_with("recipe.201")
            || r.id.starts_with("recipe.204")
            || r.output
                .as_ref()
                .and_then(|o| o.kind.as_deref())
                .is_some_and(|k| k == "item")
    };

    let cook_count = recipes.iter().filter(|r| is_cooking_recipe(r)).count();
    let diy_count = recipes.len().saturating_sub(cook_count);

    let filtered: Vec<_> = recipes
        .iter()
        .filter(|r| {
            let is_cook = is_cooking_recipe(r);
            match app.recipe_filter.as_deref() {
                Some("cook") if !is_cook => return false,
                Some("diy") if is_cook => return false,
                _ => {}
            }
            if !app.recipe_query.is_empty() {
                let name = r.name.resolve(locale).to_ascii_lowercase();
                if !name.contains(&app.recipe_query.to_ascii_lowercase()) {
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
                        .child(s.tab_recipes),
                )
                .child(badge(format!("{}", recipes.len()), Tone::Brand, &tokens)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(space::X2))
                .child(
                    chip(
                        "rc-all",
                        format!("{} ({})", s.all, recipes.len()),
                        app.recipe_filter.is_none(),
                        &tokens,
                    )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.recipe_filter = None;
                            cx.notify();
                        })),
                )
                .child(
                    chip(
                        "rc-cook",
                        format!("Cooking ({cook_count})"),
                        app.recipe_filter.as_deref() == Some("cook"),
                        &tokens,
                    )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.recipe_filter = Some("cook".to_string());
                            cx.notify();
                        })),
                )
                .child(
                    chip(
                        "rc-diy",
                        format!("DIY / Furniture ({diy_count})"),
                        app.recipe_filter.as_deref() == Some("diy"),
                        &tokens,
                    )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.recipe_filter = Some("diy".to_string());
                            cx.notify();
                        })),
                ),
        );

    let mut grid = div()
        .id("recipe-grid")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_wrap()
        .gap(px(space::X2_5));

    for entry in filtered {
        let name = entry.name.resolve(locale).to_string();
        let desc = entry.description.resolve(locale).to_string();
        let icon_url = entry.icon.clone();
        if let Some(ref url) = icon_url {
            app.request_icon(url.clone(), cx);
        }
        let icon_el = if let Some(ref url) = icon_url
            && let Some(ri) = app.render_images.get(url)
        {
            img(ri.clone())
                .w(px(44.0))
                .h(px(44.0))
                .rounded(px(radius::R2))
                .into_any_element()
        } else {
            content_placeholder(44.0, "R", &tokens).into_any_element()
        };

        let mat_summary: Vec<String> = entry
            .materials
            .iter()
            .filter_map(|m| {
                let id = m.item.as_ref()?.id.as_deref()?;
                let qty = m.qty.unwrap_or(1);
                let label = app
                    .miracle_index
                    .as_ref()
                    .and_then(|idx| idx.entries_by_id.get(id))
                    .map(|e| e.name.resolve(locale).to_string())
                    .unwrap_or_else(|| id.to_string());
                Some(format!("{label} ×{qty}"))
            })
            .collect();

        let mut c = card(&tokens).w(px(260.0)).child(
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
                        .child(
                            div()
                                .text_size(px(font::T1))
                                .text_color(tokens.fg_neutral_subtle)
                                .child(entry.id.clone()),
                        ),
                ),
        );
        if !mat_summary.is_empty() {
            c = c.child(
                div()
                    .text_size(px(font::T1))
                    .text_color(tokens.fg_neutral_muted)
                    .child(format!("{}: {}", s.materials, mat_summary.join(", "))),
            );
        } else if !desc.is_empty() {
            c = c.child(
                div()
                    .text_size(px(font::T1))
                    .text_color(tokens.fg_neutral_subtle)
                    .child(desc),
            );
        }
        grid = grid.child(c);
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
    root.child(grid)
}
