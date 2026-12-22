use crate::theme::{SeedTokens, font, radius, space};
use gpui::{
    Bounds, Context, ElementInputHandler, EntityInputHandler, FocusHandle, Focusable, Hsla,
    InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Pixels, Render, SharedString,
    Styled, TextRun, UTF16Selection, UnderlineStyle, Window, div, fill, point, px, size,
};
use std::ops::Range;

/// Lightweight single-line text input with native IME support (Korean/CJK/Latin)
/// via GPUI's `EntityInputHandler`, zero extra crate dependencies.
pub struct SearchInput {
    pub focus_handle: FocusHandle,
    content: String,
    placeholder: String,
    selected_range: Range<usize>,
    marked_range: Option<Range<usize>>,
    tokens: Option<SeedTokens>,
    last_bounds: Option<Bounds<Pixels>>,
    last_line_text: String,
    last_line_xs: Vec<(usize, Pixels)>,
}

impl SearchInput {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            content: String::new(),
            placeholder: "Search...".to_string(),
            selected_range: 0..0,
            marked_range: None,
            tokens: None,
            last_bounds: None,
            last_line_text: String::new(),
            last_line_xs: Vec::new(),
        }
    }

    pub fn value(&self) -> &str {
        &self.content
    }

    pub fn set_placeholder(&mut self, text: &str) {
        if self.placeholder != text {
            self.placeholder = text.to_string();
        }
    }

    pub fn set_tokens(&mut self, tokens: SeedTokens) {
        self.tokens = Some(tokens);
    }

    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.content.clear();
        self.selected_range = 0..0;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let clamped = offset.min(self.content.len());
        self.content[..clamped].encode_utf16().count()
    }

    fn offset_from_utf16(&self, offset_utf16: usize) -> usize {
        let mut utf16 = 0usize;
        for (idx, ch) in self.content.char_indices() {
            if utf16 >= offset_utf16 {
                return idx;
            }
            utf16 += ch.len_utf16();
        }
        self.content.len()
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range.start)..self.offset_from_utf16(range.end)
    }

    fn prev_char(&self, offset: usize) -> usize {
        self.content[..offset.min(self.content.len())]
            .char_indices()
            .next_back()
            .map(|(i, _)| i)
            .unwrap_or(0)
    }

    fn next_char(&self, offset: usize) -> usize {
        let clamped = offset.min(self.content.len());
        self.content[clamped..]
            .chars()
            .next()
            .map(|ch| clamped + ch.len_utf8())
            .unwrap_or(self.content.len())
    }

    fn x_for_index(&self, idx: usize) -> Pixels {
        self.last_line_xs
            .iter()
            .find_map(|(i, x)| (*i == idx).then_some(*x))
            .or_else(|| self.last_line_xs.last().map(|(_, x)| *x))
            .unwrap_or(px(0.0))
    }

    fn handle_key_down(
        &mut self,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = ev.keystroke.key.as_str();
        let ctrl = ev.keystroke.modifiers.control;
        match key {
            "backspace" => {
                if self.marked_range.is_some() {
                    return;
                }
                if self.selected_range.is_empty() {
                    let prev = self.prev_char(self.selected_range.end);
                    self.selected_range = prev..self.selected_range.end;
                }
                self.replace_text_in_range(None, "", window, cx);
            }
            "delete" => {
                if self.marked_range.is_some() {
                    return;
                }
                if self.selected_range.is_empty() {
                    let next = self.next_char(self.selected_range.end);
                    self.selected_range = self.selected_range.start..next;
                }
                self.replace_text_in_range(None, "", window, cx);
            }
            "left" => {
                let p = self.prev_char(self.selected_range.start);
                self.selected_range = p..p;
                cx.notify();
            }
            "right" => {
                let n = self.next_char(self.selected_range.end);
                self.selected_range = n..n;
                cx.notify();
            }
            "home" => {
                self.selected_range = 0..0;
                cx.notify();
            }
            "end" => {
                let len = self.content.len();
                self.selected_range = len..len;
                cx.notify();
            }
            "escape" => {
                self.clear(window, cx);
            }
            "a" if ctrl => {
                self.selected_range = 0..self.content.len();
                cx.notify();
            }
            "v" if ctrl => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    let clean = text.replace(['\r', '\n'], " ");
                    self.replace_text_in_range(None, &clean, window, cx);
                }
            }
            _ => {}
        }
    }
}

impl Focusable for SearchInput {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for SearchInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: false,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.content.encode_utf16().count())
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range.as_ref().map(|r| self.range_to_utf16(r))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());
        let start = range.start.min(self.content.len());
        let end = range.end.min(self.content.len());
        let mut next = String::with_capacity(self.content.len() + new_text.len());
        next.push_str(&self.content[..start]);
        next.push_str(new_text);
        next.push_str(&self.content[end..]);
        self.content = next;
        let cursor = start + new_text.len();
        self.selected_range = cursor..cursor;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());
        let start = range.start.min(self.content.len());
        let end = range.end.min(self.content.len());
        let mut next = String::with_capacity(self.content.len() + new_text.len());
        next.push_str(&self.content[..start]);
        next.push_str(new_text);
        next.push_str(&self.content[end..]);
        self.content = next;
        if !new_text.is_empty() {
            self.marked_range = Some(start..start + new_text.len());
        } else {
            self.marked_range = None;
        }
        let ins_u16 = self.offset_to_utf16(start);
        let len_u16 = new_text.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|sel| {
                self.range_from_utf16(
                    &(ins_u16 + sel.start.min(len_u16)..ins_u16 + sel.end.min(len_u16)),
                )
            })
            .unwrap_or(start + new_text.len()..start + new_text.len());
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        if self.last_line_text != self.content {
            return None;
        }
        let range = self.range_from_utf16(&range_utf16);
        Some(Bounds::from_corners(
            point(bounds.left() + self.x_for_index(range.start), bounds.top()),
            point(bounds.left() + self.x_for_index(range.end), bounds.bottom()),
        ))
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(range_utf16, bounds, window, cx)
            .into_iter()
            .collect()
    }

    fn character_index_for_point(
        &mut self,
        pt: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let local = self.last_bounds?.localize(&pt)?;
        if self.last_line_text != self.content {
            return None;
        }
        let target_x = f32::from(local.x);
        let best = self
            .last_line_xs
            .iter()
            .min_by(|a, b| (f32::from(a.1) - target_x).abs().total_cmp(&(f32::from(b.1) - target_x).abs()))
            .map(|(i, _)| *i)?;
        Some(self.offset_to_utf16(best))
    }
}

impl Render for SearchInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = self
            .tokens
            .unwrap_or_else(|| SeedTokens::for_mode(ppmap_core::ThemeMode::System, window.appearance()));
        let focused = self.focus_handle.is_focused(window);
        let content = self.content.clone();
        let placeholder = self.placeholder.clone();
        let selected_range = self.selected_range.clone();
        let marked_range = self.marked_range.clone();
        let fg: Hsla = tokens.fg_neutral;
        let fg_ph: Hsla = tokens.fg_neutral_subtle;
        let brand: Hsla = tokens.bg_brand_solid;
        let sel_bg: Hsla = tokens.bg_brand_weak;
        let entity = cx.entity();
        let fh = self.focus_handle.clone();

        let text_area = div()
            .flex_1()
            .min_w_0()
            .h(px(20.0))
            .overflow_hidden()
            .child(
                gpui::canvas(
                    move |_bounds, _window, _cx| {},
                    move |bounds, _, window, cx| {
                        let (display_str, text_color) = if content.is_empty() {
                            (placeholder.clone(), fg_ph)
                        } else {
                            (content.clone(), fg)
                        };
                        let display: SharedString = display_str.clone().into();
                        let style = window.text_style();
                        let base_run = TextRun {
                            len: display.len(),
                            font: style.font(),
                            color: text_color,
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        };
                        let runs = if let Some(ref mr) = marked_range
                            && !content.is_empty()
                            && mr.end <= display.len()
                            && mr.start < mr.end
                        {
                            vec![
                                TextRun {
                                    len: mr.start,
                                    ..base_run.clone()
                                },
                                TextRun {
                                    len: mr.end - mr.start,
                                    underline: Some(UnderlineStyle {
                                        color: Some(fg),
                                        thickness: px(1.0),
                                        wavy: false,
                                    }),
                                    ..base_run.clone()
                                },
                                TextRun {
                                    len: display.len() - mr.end,
                                    ..base_run
                                },
                            ]
                            .into_iter()
                            .filter(|r| r.len > 0)
                            .collect()
                        } else {
                            vec![base_run]
                        };
                        let font_size = px(font::T2);
                        let line = window
                            .text_system()
                            .shape_line(display, font_size, &runs, None);

                        let mut xs = Vec::new();
                        if !content.is_empty() {
                            for (i, _) in content.char_indices() {
                                xs.push((i, line.x_for_index(i)));
                            }
                            xs.push((content.len(), line.x_for_index(content.len())));
                        } else {
                            xs.push((0, px(0.0)));
                        }

                        if focused && !selected_range.is_empty() && !content.is_empty() {
                            let sx = line.x_for_index(selected_range.start.min(content.len()));
                            let ex = line.x_for_index(selected_range.end.min(content.len()));
                            window.paint_quad(fill(
                                Bounds::from_corners(
                                    point(bounds.left() + sx, bounds.top()),
                                    point(bounds.left() + ex, bounds.bottom()),
                                ),
                                sel_bg,
                            ));
                        }

                        let _ = line.paint(
                            point(bounds.left(), bounds.top() + px(1.0)),
                            font_size + px(4.0),
                            gpui::TextAlign::Left,
                            None,
                            window,
                            cx,
                        );

                        if focused && selected_range.is_empty() {
                            let cx_pos = if content.is_empty() {
                                px(0.0)
                            } else {
                                line.x_for_index(selected_range.end.min(content.len()))
                            };
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(bounds.left() + cx_pos, bounds.top() + px(1.0)),
                                    size(px(1.5), (bounds.bottom() - bounds.top() - px(2.0)).max(px(12.0))),
                                ),
                                brand,
                            ));
                        }

                        window.handle_input(
                            &fh,
                            ElementInputHandler::new(bounds, entity.clone()),
                            cx,
                        );

                        entity.update(cx, |this, _| {
                            this.last_bounds = Some(bounds);
                            this.last_line_text = content.clone();
                            this.last_line_xs = xs;
                        });
                    },
                )
                .size_full(),
            );

        let mut row = div()
            .id("omni-search-input")
            .track_focus(&self.focus_handle)
            .w(px(210.0))
            .h(px(30.0))
            .px(px(space::X2_5))
            .rounded(px(radius::R2))
            .bg(tokens.bg_layer_floating)
            .border_1()
            .border_color(if focused {
                tokens.bg_brand_solid
            } else {
                tokens.stroke_neutral_muted
            })
            .flex()
            .items_center()
            .gap(px(space::X1_5))
            .cursor_text()
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, window, cx| {
                this.focus_handle.focus(window, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(Self::handle_key_down))
            .child(
                div()
                    .text_size(px(font::T2))
                    .text_color(tokens.fg_neutral_subtle)
                    .child("⌕"),
            )
            .child(text_area);

        if !self.content.is_empty() {
            row = row.child(
                div()
                    .id("omni-search-clear")
                    .px(px(2.0))
                    .text_size(px(font::T2))
                    .text_color(tokens.fg_neutral_subtle)
                    .cursor_pointer()
                    .hover(|st| st.text_color(tokens.fg_neutral))
                    .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, window, cx| {
                        this.clear(window, cx);
                        cx.stop_propagation();
                    }))
                    .child("×"),
            );
        }

        row
    }
}
