use crate::app::PpMapApp;
use crate::components::{
    ButtonVariant, Tone, action_button, badge, card, card_header, chip,
    segmented_item, segmented_shell,
};
use crate::i18n::ui_strings;
use crate::theme::{font, space};
use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use ppmap_api::Locale;
use ppmap_core::{GameProfile, ThemeMode};

pub fn render_settings_view(app: &mut PpMapApp, window: &Window, cx: &mut Context<PpMapApp>) -> impl IntoElement {
    let tokens = app.tokens(window);
    let locale = app.locale();
    let s = ui_strings(locale);

    // Language picker with ALL 15 MiracleParade locales
    let mut lang_chips = div().flex().flex_wrap().gap(px(space::X2));
    for &loc in Locale::ALL {
        let active = loc == locale;
        let id = format!("loc-{}", loc.code());
        lang_chips = lang_chips.child(
            chip(id, loc.native_name(), active, &tokens).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.settings.locale = loc.code().to_string();
                    this.save_settings();
                    cx.notify();
                },
            )),
        );
    }

    let lang_card = card(&tokens)
        .child(card_header(s.settings_language, None, &tokens))
        .child(lang_chips);

    let appearance_card = card(&tokens)
        .child(card_header(s.settings_theme, None, &tokens))
        .child(
            segmented_shell(&tokens)
                .child(
                    segmented_item("th-sys", s.theme_system, app.settings.theme == ThemeMode::System, &tokens)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.theme = ThemeMode::System;
                            this.save_settings();
                            cx.notify();
                        })),
                )
                .child(
                    segmented_item("th-dark", s.theme_dark, app.settings.theme == ThemeMode::Dark, &tokens)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.theme = ThemeMode::Dark;
                            this.save_settings();
                            cx.notify();
                        })),
                )
                .child(
                    segmented_item("th-light", s.theme_light, app.settings.theme == ThemeMode::Light, &tokens)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.theme = ThemeMode::Light;
                            this.save_settings();
                            cx.notify();
                        })),
                ),
        );

    let profile_card = card(&tokens)
        .child(card_header(s.settings_profile, None, &tokens))
        .child(
            segmented_shell(&tokens)
                .child(
                    segmented_item("pf-auto", s.profile_auto, app.settings.profile == GameProfile::Auto, &tokens)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.profile = GameProfile::Auto;
                            this.save_settings();
                            cx.notify();
                        })),
                )
                .child(
                    segmented_item("pf-dom", s.profile_domestic, app.settings.profile == GameProfile::Domestic, &tokens)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.profile = GameProfile::Domestic;
                            this.save_settings();
                            cx.notify();
                        })),
                )
                .child(
                    segmented_item("pf-intl", s.profile_international, app.settings.profile == GameProfile::International, &tokens)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.profile = GameProfile::International;
                            this.save_settings();
                            cx.notify();
                        })),
                ),
        );

    let cache_mb = app.cache_size_bytes() as f64 / (1024.0 * 1024.0);
    let cache_card = card(&tokens)
        .child(card_header(
            s.settings_cache,
            Some(badge(format!("{cache_mb:.2} MB"), Tone::Neutral, &tokens).into_any_element()),
            &tokens,
        ))
        .child(
            div()
                .flex()
                .gap(px(space::X2))
                .child(
                    action_button("btn-api-refresh", s.refresh_api, ButtonVariant::BrandSolid, &tokens)
                        .on_click(cx.listener(|this, _, _, cx| this.start_miracle_sync(true, cx))),
                )
                .child(
                    action_button("btn-cache-clear", s.clear_cache, ButtonVariant::CriticalWeak, &tokens)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.clear_runtime_cache(cx);
                        })),
                ),
        );

    let diag_card = card(&tokens)
        .child(card_header(s.settings_diagnostics, None, &tokens))
        .child(
            div()
                .flex()
                .gap(px(space::X2))
                .child(
                    action_button("btn-diag-export", s.export_diagnostics, ButtonVariant::NeutralWeak, &tokens)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.export_diagnostics(cx);
                        })),
                ),
                // Update check temporarily disabled.
        );

    let credit = div()
        .w_full()
        .pt(px(space::X1))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(space::X2))
        .text_size(px(font::T1))
        .text_color(tokens.fg_neutral_subtle)
        .child(
            div()
                .id("credit-source")
                .cursor_pointer()
                .hover(|st| st.text_color(tokens.fg_brand))
                .on_click(|_, _, _| {
                    let _ = open::that("https://github.com/WeskNissenFOX/petitplanet-resource-map");
                })
                .child("Source: WeskNissenFOX"),
        )
        .child("·")
        .child(
            div()
                .id("credit-data")
                .cursor_pointer()
                .hover(|st| st.text_color(tokens.fg_brand))
                .on_click(|_, _, _| {
                    let _ = open::that("https://miracleparade.com");
                })
                .child("Data: miracleparade.com"),
        );

    let scroll = div()
        .id("settings-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(space::X3))
        .child(
            div()
                .text_size(px(font::T7))
                .font_weight(FontWeight::BOLD)
                .text_color(tokens.fg_neutral)
                .child(s.tab_settings),
        );

    scroll
        .child(lang_card)
        .child(
            div()
                .w_full()
                .flex()
                .gap(px(space::X3))
                .child(appearance_card.flex_1())
                .child(profile_card.flex_1()),
        )
        .child(
            div()
                .w_full()
                .flex()
                .gap(px(space::X3))
                .child(cache_card.flex_1())
                .child(diag_card.flex_1()),
        )
        .child(credit)
}
