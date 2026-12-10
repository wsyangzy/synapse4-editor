use gpui::{
    App, AppContext as _, ClickEvent, ClipboardItem, Context, Entity, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window, div,
    prelude::FluentBuilder as _, px, rgb, rgba,
};
use gpui_component::{
    Disableable as _, IconName, Sizable as _, WindowExt as _,
    button::{Button, ButtonVariants as _},
    input::{Input, InputEvent, InputState},
    notification::NotificationType,
    scroll::ScrollableElement as _,
};
use serde_json::Value;

use crate::{
    device::{self, DeckSection, DeviceKind},
    editor::{Editor, ReplaceAction},
    schema, theme,
};

pub fn push_toast(
    kind: NotificationType,
    message: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut App,
) {
    window.push_notification((kind, message.into()), cx);
}

pub fn open_hash_sheet(editor: &mut Editor, window: &mut Window, cx: &mut Context<Editor>) {
    let Some(profile) = editor.document.as_ref().and_then(|d| d.profile()) else {
        return;
    };
    let valid = profile.hash_valid;
    let original = profile.original_hash.clone();
    let computed = profile.computed_hash.clone();

    window.open_sheet(cx, move |sheet, _, _| {
        let orig_val = original.clone();
        let orig_copy = original.clone();
        let comp_val = computed.clone();
        let comp_copy = computed.clone();
        sheet
            .size(px(420.))
            .title(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::RAZER_GREEN))
                    .child("PROFILE MD5 签名校验"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(hash_box(
                        "文件中原始签名",
                        orig_val,
                        move |_, window, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(orig_copy.clone()));
                            push_toast(NotificationType::Info, "已复制原始 MD5", window, cx);
                        },
                    ))
                    .child(hash_box(
                        "当前实时重算签名",
                        comp_val,
                        move |_, window, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(comp_copy.clone()));
                            push_toast(NotificationType::Info, "已复制当前 MD5", window, cx);
                        },
                    ))
                    .child(
                        div()
                            .p_3()
                            .rounded(px(5.))
                            .border_1()
                            .border_color(rgba(if valid { 0x44d62c55 } else { 0xf59e0b55 }))
                            .bg(rgb(if valid {
                                theme::RAZER_GREEN_TINT
                            } else {
                                theme::BG_CONTROL
                            }))
                            .text_size(px(12.))
                            .text_color(rgb(if valid {
                                theme::RAZER_GREEN
                            } else {
                                theme::CURVE_AMBER
                            }))
                            .child(if valid {
                                "签名校验一致：当前配置可直接导入官方 Razer Synapse 4。"
                            } else {
                                "配置已发生变更：执行保存或导出时会自动按递归键序规范化重算 MD5。"
                            }),
                    ),
            )
    });
}

fn hash_box(
    label: &'static str,
    value: String,
    on_copy: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded(px(5.))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .bg(rgb(theme::BG_CONTROL))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(theme::TEXT_SECONDARY))
                        .child(label),
                )
                .child(
                    Button::new(format!("copy-{label}"))
                        .icon(IconName::Copy)
                        .label("复制")
                        .xsmall()
                        .ghost()
                        .on_click(on_copy),
                ),
        )
        .child(
            div()
                .font_family("Cascadia Mono")
                .text_size(px(11.5))
                .text_color(rgb(theme::TEXT_PRIMARY))
                .child(value),
        )
}

pub fn open_lut_sheet(editor: &mut Editor, window: &mut Window, cx: &mut Context<Editor>) {
    let samples = editor
        .curve()
        .and_then(|c| c.get("customSensorAccelerations"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    window.open_sheet(cx, move |sheet, _, _| {
        let rows = samples
            .iter()
            .enumerate()
            .map(|(idx, val)| {
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(26.))
                    .px_3()
                    .border_b_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .font_family("Cascadia Mono")
                    .text_size(px(11.))
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(format!("#{:03}", idx + 1)),
                    )
                    .child(
                        div().text_color(rgb(theme::TEXT_PRIMARY)).child(
                            val.as_f64()
                                .map_or_else(|| val.to_string(), |n| format!("{n:.10}")),
                        ),
                    )
            })
            .collect::<Vec<_>>();

        sheet
            .size(px(400.))
            .title(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme::RAZER_GREEN))
                            .child("250 点硬件采样表 (LUT)"),
                    )
                    .child(
                        div()
                            .font_family("Cascadia Mono")
                            .text_size(px(11.))
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(format!("{} 点", samples.len())),
                    ),
            )
            .child(
                div()
                    .id("lut-sheet-list")
                    .flex()
                    .flex_col()
                    .h(px(520.))
                    .rounded(px(5.))
                    .border_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .bg(rgb(theme::BG_CONTROL))
                    .overflow_y_scrollbar()
                    .children(rows),
            )
    });
}

struct SearchSheetView {
    editor: WeakEntity<Editor>,
    profile: Value,
    device_kind: DeviceKind,
    sections: Vec<DeckSection>,
    input: Entity<InputState>,
    _sub: Subscription,
}

impl SearchSheetView {
    fn new(
        editor: WeakEntity<Editor>,
        profile: Value,
        device_kind: DeviceKind,
        sections: Vec<DeckSection>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("搜索中文名称、说明或 JSON 键（如 死区 / dpi / snapTap）...")
        });
        input.update(cx, |s, cx| s.focus(window, cx));
        let sub = cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::Change => cx.notify(),
            InputEvent::PressEnter { .. } => {
                let query = this.input.read(cx).value().to_string();
                if let Some(first) = schema::search_profile(&this.profile, &query)
                    .into_iter()
                    .next()
                {
                    let _ = this.editor.update(cx, |ed, cx| {
                        ed.jump_to_pointer(&first.top_key, first.pointer, window, cx);
                    });
                    window.close_sheet(cx);
                }
            }
            _ => {}
        });
        Self {
            editor,
            profile,
            device_kind,
            sections,
            input,
            _sub: sub,
        }
    }
}

impl Render for SearchSheetView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.input.read(cx).value().to_string();
        let hits = schema::search_profile(&self.profile, &query);
        let rows = hits
            .into_iter()
            .enumerate()
            .map(|(idx, hit)| {
                let editor = self.editor.clone();
                let top_key = hit.top_key.clone();
                let pointer = hit.pointer.clone();
                let section_id = device::section_for_pointer(
                    self.device_kind,
                    &hit.top_key,
                    &hit.pointer,
                    &self.profile,
                );
                let section_title = self
                    .sections
                    .iter()
                    .find(|section| section.id == section_id)
                    .map_or("配置字段", |section| section.title);
                div()
                    .id(format!("search-hit-{idx}"))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .px_3()
                    .py_2()
                    .border_b_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(theme::BG_HOVER)))
                    .on_click(move |_, window, cx| {
                        let _ = editor.update(cx, |ed, cx| {
                            ed.jump_to_pointer(&top_key, pointer.clone(), window, cx);
                        });
                        window.close_sheet(cx);
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme::TEXT_PRIMARY))
                                    .child(hit.title),
                            )
                            .child(
                                div()
                                    .font_family("Cascadia Mono")
                                    .text_size(px(11.))
                                    .text_color(rgb(theme::RAZER_GREEN))
                                    .child(hit.preview),
                            ),
                    )
                    .child(
                        div()
                            .font_family("Cascadia Mono")
                            .text_size(px(10.))
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(hit.pointer),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgb(theme::TEXT_SECONDARY))
                            .child(format!("所属区块 · {section_title}")),
                    )
            })
            .collect::<Vec<_>>();

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Input::new(&self.input).small())
            .child(
                div()
                    .id("search-results-list")
                    .flex()
                    .flex_col()
                    .h(px(480.))
                    .rounded(px(5.))
                    .border_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .bg(rgb(theme::BG_CONTROL))
                    .overflow_y_scrollbar()
                    .when(rows.is_empty(), |box_el| {
                        box_el.child(
                            div()
                                .p_4()
                                .text_size(px(12.))
                                .text_color(rgb(theme::TEXT_MUTED))
                                .child("没有匹配的配置字段"),
                        )
                    })
                    .children(rows),
            )
    }
}

pub fn open_search_sheet(editor: &mut Editor, window: &mut Window, cx: &mut Context<Editor>) {
    let Some(profile) = editor.profile().cloned() else {
        return;
    };
    let weak = cx.entity().downgrade();
    let device_kind = editor.device_kind();
    let sections = editor.sections();
    let view = cx.new(|cx| SearchSheetView::new(weak, profile, device_kind, sections, window, cx));
    window.open_sheet(cx, move |sheet, _, _| {
        sheet
            .size(px(460.))
            .title(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::RAZER_GREEN))
                    .child("快速检索配置项 (Ctrl+K)"),
            )
            .child(view.clone())
    });
}

struct JsonSheetView {
    editor: WeakEntity<Editor>,
    pointer: String,
    input: Entity<InputState>,
    error: Option<String>,
    _sub: Subscription,
}

impl JsonSheetView {
    fn new(
        editor: WeakEntity<Editor>,
        pointer: String,
        initial: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .default_value(initial)
        });
        let sub = cx.subscribe_in(&input, window, |this, _, event, _, cx| {
            if let InputEvent::Change = event {
                let raw = this.input.read(cx).value().to_string();
                this.error = serde_json::from_str::<Value>(&raw)
                    .err()
                    .map(|error| format!("JSON 格式错误：{error}"));
                cx.notify();
            }
        });
        Self {
            editor,
            pointer,
            input,
            error: None,
            _sub: sub,
        }
    }

    fn apply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw = self.input.read(cx).value().to_string();
        match serde_json::from_str::<Value>(&raw) {
            Ok(parsed) => {
                let ptr = self.pointer.clone();
                let _ = self.editor.update(cx, |ed, cx| {
                    ed.apply(&ptr, parsed, window, cx);
                });
                window.close_sheet(cx);
            }
            Err(err) => {
                self.error = Some(format!("JSON 格式错误：{err}"));
                cx.notify();
            }
        }
    }
}

impl Render for JsonSheetView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let can_apply = self.error.is_none();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .font_family("Cascadia Mono")
                    .text_size(px(11.))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(self.pointer.clone()),
            )
            .child(Input::new(&self.input).h(px(360.)))
            .when_some(self.error.clone(), |col, msg| {
                col.child(
                    div()
                        .text_size(px(11.5))
                        .text_color(rgb(theme::ERROR_RED))
                        .child(msg),
                )
            })
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        Button::new("json-cancel")
                            .label("取消")
                            .small()
                            .ghost()
                            .on_click(|_, window, cx| window.close_sheet(cx)),
                    )
                    .child(
                        Button::new("json-apply")
                            .label("应用 JSON")
                            .small()
                            .primary()
                            .disabled(!can_apply)
                            .on_click(cx.listener(|this, _, window, cx| this.apply(window, cx))),
                    ),
            )
    }
}

pub fn open_json_editor_sheet(
    _editor: &mut Editor,
    title: String,
    pointer: String,
    value: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) {
    let pretty = serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string());
    let weak = cx.entity().downgrade();
    let view = cx.new(|cx| JsonSheetView::new(weak, pointer, pretty, window, cx));
    window.open_sheet(cx, move |sheet, _, _| {
        sheet
            .size(px(480.))
            .title(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::RAZER_GREEN))
                    .child(format!("高级 JSON 编辑 · {title}")),
            )
            .child(view.clone())
    });
}

pub fn open_unsaved_dialog(
    editor: WeakEntity<Editor>,
    replace: ReplaceAction,
    window: &mut Window,
    cx: &mut App,
) {
    let action_desc = match replace {
        ReplaceAction::Open(_) => "打开另一个配置文件",
        ReplaceAction::CloseDocument => "关闭当前配置文件",
    };

    window.open_dialog(cx, move |dialog, _, _| {
        let ed_d = editor.clone();
        let ed_s = editor.clone();
        let r_d = replace.clone();
        let r_s = replace.clone();
        dialog
            .w(px(430.))
            .overlay_closable(false)
            .title("保存未提交的更改？")
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(rgb(theme::TEXT_SECONDARY))
                    .child(format!("当前配置存在尚未保存的修改。继续将{action_desc}。")),
            )
            .footer(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .w_full()
                    .child(
                        Button::new("dlg-cancel")
                            .label("取消")
                            .small()
                            .ghost()
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("dlg-discard")
                            .label("放弃更改")
                            .small()
                            .danger()
                            .on_click(move |_, window, cx| {
                                window.close_dialog(cx);
                                let _ = ed_d.update(cx, |ed, cx| {
                                    ed.execute_replace(r_d.clone(), false, window, cx);
                                });
                            }),
                    )
                    .child(
                        Button::new("dlg-save")
                            .label("保存并继续")
                            .small()
                            .primary()
                            .on_click(move |_, window, cx| {
                                window.close_dialog(cx);
                                let _ = ed_s.update(cx, |ed, cx| {
                                    ed.execute_replace(r_s.clone(), true, window, cx);
                                });
                            }),
                    ),
            )
    });
}
