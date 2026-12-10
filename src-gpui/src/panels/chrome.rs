use gpui::{
    Anchor, AnyElement, Context, Entity, FontWeight, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window,
    WindowControlArea, div, img, prelude::FluentBuilder as _, px, rgb, rgba,
};
use gpui_component::{
    Disableable as _, IconName, Sizable as _, TitleBar,
    button::{Button, ButtonVariants as _},
    popover::Popover,
};
use serde_json::Value;

use crate::{
    device::{self, DeckSection, DeviceKind, SectionId},
    document::{ParameterChange, profile_name},
    editor::Editor,
    panels::drawers,
    theme,
};

pub fn render_titlebar(
    editor: &mut Editor,
    _window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let has_doc = editor.document.is_some();
    let busy = editor.is_busy();
    let dirty = editor.dirty();
    let kind = editor.device_kind();
    let can_undo = editor.document.as_ref().is_some_and(|d| d.can_undo());
    let can_redo = editor.document.as_ref().is_some_and(|d| d.can_redo());
    let undo_len = editor.document.as_ref().map_or(0, |d| d.undo_len());
    let parameter_changes = if dirty {
        editor
            .document
            .as_ref()
            .map(|doc| doc.parameter_changes())
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let profile_names = if dirty {
        editor
            .document
            .as_ref()
            .map(|doc| {
                doc.current
                    .profiles
                    .iter()
                    .map(|profile| profile_name(profile).to_owned())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let hash_valid = editor
        .document
        .as_ref()
        .and_then(|d| d.profile())
        .is_some_and(|p| p.hash_valid);

    let device_title = crate::APP_NAME;

    let cat_color = match kind {
        DeviceKind::Mouse => (theme::RAZER_GREEN, theme::RAZER_GREEN_TINT, 0x44d62c44),
        DeviceKind::Keyboard => (theme::INFO_BLUE, 0x152030, 0x60a5fa44),
        _ => (theme::TEXT_SECONDARY, theme::BG_PANEL_HEADER, 0x9aa4b233),
    };

    let left = div()
        .flex()
        .items_center()
        .gap_2()
        .min_w_0()
        .h_full()
        .window_control_area(WindowControlArea::Drag)
        .child(img("app-icon.ico").size(px(20.)))
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_PRIMARY))
                .truncate()
                .child(device_title),
        )
        .when(has_doc, |row| {
            row.child(
                div()
                    .px(px(6.))
                    .py(px(1.))
                    .rounded(px(3.))
                    .bg(rgb(cat_color.1))
                    .border_1()
                    .border_color(rgba(cat_color.2))
                    .font_family("Cascadia Mono")
                    .text_size(px(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(cat_color.0))
                    .child(kind.badge()),
            )
        })
        .when(dirty, |row| {
            row.child(render_parameter_changes_popover(
                parameter_changes,
                profile_names,
                cx.entity(),
            ))
        });

    let profiles = editor.document.as_ref().map(|doc| {
        let selected = doc.selected;
        let items = doc
            .current
            .profiles
            .iter()
            .enumerate()
            .map(|(index, profile)| {
                let active = index == selected;
                div()
                    .id(format!("top-profile-{index}"))
                    .flex()
                    .items_center()
                    .h(px(24.))
                    .px_3()
                    .rounded(px(4.))
                    .bg(rgb(if active {
                        theme::BG_ACTIVE
                    } else {
                        theme::BG_CONTROL
                    }))
                    .text_size(px(11.5))
                    .font_weight(if active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(rgb(if active {
                        theme::TEXT_PRIMARY
                    } else {
                        theme::TEXT_SECONDARY
                    }))
                    .cursor_pointer()
                    .hover(|s| s.text_color(rgb(theme::TEXT_PRIMARY)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.select_profile(index, window, cx);
                    }))
                    .child(profile_name(profile).to_owned())
            })
            .collect::<Vec<_>>();
        div()
            .id("top-profiles")
            // Windows 标题栏命中检查使用完整 hitbox 列表，需要遮挡底层 Drag 区域。
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .flex()
            .items_center()
            .gap(px(2.))
            .p(px(2.))
            .rounded(px(5.))
            .border_1()
            .border_color(rgb(theme::BORDER_SUBTLE))
            .bg(rgb(theme::BG_CONTROL))
            .children(items)
    });

    let actions = div()
        .id("titlebar-actions")
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .flex()
        .items_center()
        .gap_1()
        .flex_none()
        .child(
            Button::new("tb-open")
                .icon(IconName::FolderOpen)
                .label("打开")
                .xsmall()
                .ghost()
                .disabled(busy)
                .tooltip("打开配置 (Ctrl+O)")
                .on_click(cx.listener(|this, _, window, cx| this.open_picker(window, cx))),
        )
        .child(
            Button::new("tb-undo")
                .icon(IconName::Undo2)
                .xsmall()
                .ghost()
                .disabled(busy || !can_undo)
                .tooltip(format!("撤销 (Ctrl+Z · {undo_len} 步)"))
                .on_click(cx.listener(|this, _, window, cx| this.history(false, window, cx))),
        )
        .child(
            Button::new("tb-redo")
                .icon(IconName::Redo2)
                .xsmall()
                .ghost()
                .disabled(busy || !can_redo)
                .tooltip("重做 (Ctrl+Y)")
                .on_click(cx.listener(|this, _, window, cx| this.history(true, window, cx))),
        )
        .child(
            Button::new("tb-find")
                .icon(IconName::Search)
                .xsmall()
                .ghost()
                .disabled(busy || !has_doc)
                .tooltip("全局查找配置项 (Ctrl+K)")
                .on_click(cx.listener(|this, _, window, cx| {
                    drawers::open_search_sheet(this, window, cx);
                })),
        )
        .when(has_doc, |row| {
            row.child(
                Button::new("tb-raw-config")
                    .label("原始配置")
                    .xsmall()
                    .ghost()
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.select_section(SectionId::MetadataAndExtra, window, cx);
                    })),
            )
        })
        .when(has_doc, |row| {
            row.child(
                div()
                    .id("tb-md5")
                    .flex()
                    .items_center()
                    .gap_1()
                    .h(px(24.))
                    .px_2()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(rgba(if hash_valid { 0x44d62c44 } else { 0xf59e0b55 }))
                    .bg(rgb(theme::BG_CONTROL))
                    .font_family("Cascadia Mono")
                    .text_size(px(10.5))
                    .text_color(rgb(if hash_valid {
                        theme::RAZER_GREEN
                    } else {
                        theme::CURVE_AMBER
                    }))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(theme::BG_HOVER)))
                    .on_click(cx.listener(|this, _, window, cx| {
                        drawers::open_hash_sheet(this, window, cx);
                    }))
                    .child(if hash_valid {
                        "MD5 ✓"
                    } else {
                        "MD5 待更新"
                    }),
            )
        })
        .child(
            Button::new("tb-export")
                .label("导出")
                .xsmall()
                .ghost()
                .disabled(busy || !has_doc)
                .tooltip("导出副本 (Ctrl+Shift+S)")
                .on_click(cx.listener(|this, _, window, cx| this.save(true, window, cx))),
        )
        .child({
            let save = Button::new("tb-save")
                .label("保存")
                .xsmall()
                .disabled(busy || !has_doc)
                .tooltip("保存并重算 MD5 (Ctrl+S)")
                .on_click(cx.listener(|this, _, window, cx| this.save(false, window, cx)));
            if has_doc && dirty {
                save.primary()
            } else {
                save.outline()
            }
        });

    TitleBar::new()
        .h(px(42.))
        .bg(rgb(theme::BG_CHROME))
        .border_b_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .w_full()
                .h_full()
                .gap_3()
                .pr_2()
                .child(div().flex_1().min_w_0().h_full().child(left))
                .when_some(profiles, |bar, p| bar.child(p))
                .child(actions),
        )
        .into_any_element()
}

fn render_parameter_changes_popover(
    changes: Vec<ParameterChange>,
    profile_names: Vec<String>,
    editor: Entity<Editor>,
) -> Popover {
    let change_count = changes.len();
    let profile_count = profile_names.len();
    let trigger = Button::new("tb-unsaved-changes-trigger")
        .label(format!("未保存 · {change_count}"))
        .xsmall()
        .ghost()
        .text_color(rgb(theme::CURVE_AMBER))
        .bg(rgba(0xf59e0b22))
        .border_1()
        .border_color(rgba(0xf59e0b55));

    Popover::new("tb-unsaved-changes")
        .anchor(Anchor::TopLeft)
        .trigger(trigger)
        .content(move |_, _, cx| {
            let popover = cx.entity();
            let rows = changes
                .iter()
                .enumerate()
                .map(|(index, change)| {
                    let title = parameter_title(change);
                    let summary = parameter_value_summary(change);
                    let profile_name = profile_names
                        .get(change.profile_index)
                        .cloned()
                        .unwrap_or_else(|| "配置方案".to_owned());
                    let pointer = change.pointer.clone();
                    let top_key = pointer_top_key(&pointer);
                    let profile_index = change.profile_index;
                    let editor = editor.clone();
                    let popover = popover.clone();

                    Button::new(format!("tb-unsaved-change-{index}"))
                        .w_full()
                        .h_auto()
                        .px_2()
                        .py_2()
                        .ghost()
                        .justify_start()
                        .hover(|style| style.bg(rgb(theme::BG_HOVER)))
                        .on_click(move |_, window, cx| {
                            let _ = popover.update(cx, |state, popover_cx| {
                                state.dismiss(window, popover_cx);
                            });
                            let _ = editor.update(cx, |editor, editor_cx| {
                                if editor
                                    .document
                                    .as_ref()
                                    .is_some_and(|doc| doc.selected != profile_index)
                                {
                                    editor.select_profile(profile_index, window, editor_cx);
                                }
                                editor.jump_to_pointer(
                                    &top_key,
                                    pointer.clone(),
                                    window,
                                    editor_cx,
                                );
                            });
                        })
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .w_full()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .w_full()
                                        .child(
                                            div()
                                                .min_w_0()
                                                .flex_1()
                                                .truncate()
                                                .text_size(px(12.))
                                                .text_color(rgb(theme::TEXT_PRIMARY))
                                                .child(title),
                                        )
                                        .when(profile_count > 1, |row| {
                                            row.child(
                                                div()
                                                    .flex_none()
                                                    .text_size(px(10.))
                                                    .text_color(rgb(theme::TEXT_MUTED))
                                                    .child(profile_name),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .font_family("Cascadia Mono")
                                        .text_size(px(10.5))
                                        .text_color(rgb(theme::TEXT_SECONDARY))
                                        .child(summary),
                                ),
                        )
                })
                .collect::<Vec<_>>();

            div()
                .w(px(360.))
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px_1()
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme::TEXT_PRIMARY))
                                .child("待保存的参数"),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(rgb(theme::CURVE_AMBER))
                                .child(format!("{change_count} 项")),
                        ),
                )
                .child(
                    div()
                        .id("tb-unsaved-change-list")
                        .flex()
                        .flex_col()
                        .gap_1()
                        .max_h(px(360.))
                        .overflow_y_scroll()
                        .children(rows),
                )
        })
}

fn parameter_title(change: &ParameterChange) -> String {
    let key = change
        .pointer
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .replace("~1", "/")
        .replace("~0", "~");
    let fallback = Value::Null;
    let value = change
        .after
        .as_ref()
        .or(change.before.as_ref())
        .unwrap_or(&fallback);
    let metadata = crate::schema::describe(&change.pointer, &key, value);
    if metadata.title.is_empty() {
        key
    } else {
        metadata.title.to_owned()
    }
}

fn parameter_value_summary(change: &ParameterChange) -> String {
    match (&change.before, &change.after) {
        (Some(Value::Array(before)), Some(Value::Array(after))) => {
            format!("{} 项 → 已修改 {} 项", before.len(), after.len())
        }
        (Some(Value::Object(before)), Some(Value::Object(after))) => {
            format!("{} 项 → 已修改 {} 项", before.len(), after.len())
        }
        (before, after) => format!(
            "{} → {}",
            value_summary(before.as_ref()),
            value_summary(after.as_ref())
        ),
    }
}

fn value_summary(value: Option<&Value>) -> String {
    let Some(value) = value else {
        return "未设置".to_owned();
    };
    match value {
        Value::Null => "null".to_owned(),
        Value::Array(items) => format!("{} 项", items.len()),
        Value::Object(fields) => format!("{} 项", fields.len()),
        Value::String(value) => truncate_value(value),
        _ => value.to_string(),
    }
}

fn truncate_value(value: &str) -> String {
    let mut characters = value.chars();
    let preview = characters.by_ref().take(36).collect::<String>();
    if characters.next().is_some() {
        format!("{preview}…")
    } else {
        preview
    }
}

fn pointer_top_key(pointer: &str) -> String {
    pointer
        .strip_prefix('/')
        .and_then(|path| path.split('/').next())
        .unwrap_or_default()
        .replace("~1", "/")
        .replace("~0", "~")
}

pub fn render_module_tabs(
    editor: &mut Editor,
    sections: &[DeckSection],
    cx: &mut Context<Editor>,
) -> AnyElement {
    let active = editor.active_section;
    let product_title = editor
        .document
        .as_ref()
        .map(|doc| device::resolve_device_name(&doc.current, editor.device_kind()))
        .unwrap_or_default();
    let items = sections
        .iter()
        .filter(|section| section.id != SectionId::MetadataAndExtra)
        .enumerate()
        .map(|(idx, section)| {
            let is_active = section.id == active;
            let section_id = section.id;
            div()
                .id(format!("module-tab-{idx}"))
                .flex()
                .items_center()
                .justify_center()
                .flex_none()
                .h(px(28.))
                .px_5()
                .rounded(px(20.))
                .cursor_pointer()
                .text_size(px(13.))
                .bg(rgb(if is_active {
                    theme::RAZER_GREEN
                } else {
                    theme::BG_CANVAS
                }))
                .text_color(rgb(if is_active {
                    0x111111
                } else {
                    theme::TEXT_SECONDARY
                }))
                .hover(|s| {
                    s.text_color(rgb(if is_active {
                        0x111111
                    } else {
                        theme::TEXT_PRIMARY
                    }))
                })
                .active(|s| {
                    s.bg(rgb(if is_active {
                        theme::RAZER_GREEN_HOVER
                    } else {
                        theme::RAZER_GREEN_TINT
                    }))
                    .text_color(rgb(if is_active {
                        0x111111
                    } else {
                        theme::RAZER_GREEN
                    }))
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.select_section(section_id, window, cx);
                }))
                .child(section.title)
        })
        .collect::<Vec<_>>();
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .w_full()
        .h(px(92.))
        .px_4()
        .bg(rgb(theme::BG_CANVAS))
        .flex_none()
        .child(
            div()
                .max_w_full()
                .truncate()
                .text_size(px(14.))
                .text_color(rgb(theme::TEXT_SECONDARY))
                .child(product_title),
        )
        .child(
            div()
                .id("module-tabs-scroll")
                .flex()
                .items_center()
                .min_w_0()
                .max_w_full()
                .overflow_x_scroll()
                .gap_3()
                .children(items),
        )
        .into_any_element()
}

pub fn render_status_bar(editor: &Editor) -> AnyElement {
    let left_text = if let Some(doc) = &editor.document {
        let name = doc
            .path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("配置文件");
        format!(
            "{name}  ·  PID 0x{:04X}  ·  {} 个配置方案",
            doc.current.product_id,
            doc.current.profiles.len()
        )
    } else if let Some(error) = &editor.startup_error {
        format!("启动文件无法加载：{error}")
    } else {
        "未打开配置 · 支持拖放 .synapse4 / .json 文件".to_owned()
    };
    let right_text = if let Some(message) = editor.busy_message() {
        message.to_owned()
    } else if editor.document.is_none() {
        "离线本地编辑 · 自动重算 MD5".to_owned()
    } else if editor.dirty() {
        "存在未保存修改 · 保存时自动创建 .bak 备份".to_owned()
    } else {
        "所有更改均已同步".to_owned()
    };

    div()
        .flex()
        .items_center()
        .justify_between()
        .w_full()
        .h(px(28.))
        .px_4()
        .flex_none()
        .bg(rgb(theme::BG_CHROME))
        .border_t_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .font_family("Cascadia Mono")
        .text_size(px(10.5))
        .text_color(rgb(theme::TEXT_MUTED))
        .child(left_text)
        .child(
            div()
                .text_color(rgb(if editor.dirty() {
                    theme::CURVE_AMBER
                } else {
                    theme::TEXT_MUTED
                }))
                .child(right_text),
        )
        .into_any_element()
}
