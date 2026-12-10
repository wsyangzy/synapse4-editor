use gpui::{
    AnyElement, Context, IntoElement, ParentElement as _, Styled as _, Window, div, px, rgb,
};
use gpui_component::{
    Sizable as _,
    button::{Button, ButtonVariants as _},
    switch::Switch,
};
use serde_json::{Value, json};

use crate::{device::DeviceKind, editor::Editor, panels::drawers, schema, theme};

/// 原始配置页保留全部顶层字段的编辑入口，包括空容器与未知字段。
pub fn render_metadata_and_extra(
    editor: &mut Editor,
    _kind: DeviceKind,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let mut rows = Vec::new();
    for (key, value) in schema::entries(profile) {
        let pointer = schema::child_path("", &key);
        rows.push(render_generic_row(
            editor, &key, value, &pointer, window, cx,
        ));
    }

    let body = div().flex().flex_col().gap_1().children(rows);

    theme::driver_panel(
        "原始配置",
        None,
        None,
        Some("当前配置的全部原始字段。点击数值编辑，复杂内容通过 JSON 抽屉修改。".into()),
        body.into_any_element(),
        window,
        cx,
    )
    .into_any_element()
}

/// 渲染未知/非鼠键设备的核心参数区（跳过灯光与 name/guid）。
pub fn render_generic_core(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let mut rows = Vec::new();
    for (key, val) in schema::entries(profile) {
        if matches!(key.as_str(), "name" | "guid")
            || crate::device::LIGHTING_POWER_KEYS.contains(&key.as_str())
            || !schema::has_content(val)
        {
            continue;
        }
        let ptr = schema::child_path("", &key);
        rows.push(render_generic_row(editor, &key, val, &ptr, window, cx));
    }
    theme::driver_panel(
        "设备全部参数",
        None,
        None,
        None,
        div()
            .flex()
            .flex_col()
            .gap_1()
            .children(rows)
            .into_any_element(),
        window,
        cx,
    )
    .into_any_element()
}

/// 渲染单条无损通用配置行：Bool→Switch，标量→内联编辑，复杂对象/数组→右侧 JSON 抽屉。
pub fn render_generic_row(
    editor: &mut Editor,
    key: &str,
    value: &Value,
    pointer: &str,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let meta = schema::describe(pointer, key, value);
    let title = if meta.title.is_empty() {
        key.to_owned()
    } else {
        meta.title.to_owned()
    };
    let highlighted = editor.highlight_path.as_deref().is_some_and(|target| {
        target == pointer
            || target
                .strip_prefix(pointer)
                .is_some_and(|nested| nested.starts_with('/'))
    });

    let control: AnyElement = match value {
        Value::Bool(enabled) => {
            let target = pointer.to_owned();
            Switch::new(format!("gen-sw-{pointer}"))
                .checked(*enabled)
                .small()
                .on_click(cx.listener(move |this, checked: &bool, window, cx| {
                    this.apply(&target, json!(*checked), window, cx);
                }))
                .into_any_element()
        }
        Value::Object(_) | Value::Array(_) => {
            let summary = schema::format_preview(pointer, key, value);
            let title_clone = title.clone();
            let ptr_clone = pointer.to_owned();
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .font_family("Cascadia Mono")
                        .text_size(px(11.))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(summary),
                )
                .child(
                    Button::new(format!("gen-json-{pointer}"))
                        .label("编辑 JSON")
                        .xsmall()
                        .outline()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if let Some(value) = this
                                .profile()
                                .and_then(|profile| profile.pointer(&ptr_clone))
                                .cloned()
                            {
                                drawers::open_json_editor_sheet(
                                    this,
                                    title_clone.clone(),
                                    ptr_clone.clone(),
                                    &value,
                                    window,
                                    cx,
                                );
                            }
                        })),
                )
                .into_any_element()
        }
        _ => {
            let raw = if let Some(s) = value.as_str() {
                s.to_owned()
            } else {
                value.to_string()
            };
            let display = schema::format_preview(pointer, key, value);
            editor.render_inline_or_value(pointer, display, raw, px(220.), window, cx)
        }
    };

    let marker = source_marker_for_field(key, pointer, value, cx);

    theme::inspector_row_with_marker(
        title,
        meta.description,
        Some(pointer.to_owned().into()),
        highlighted,
        control,
        marker,
    )
    .into_any_element()
}

pub fn source_marker_for_field(
    key: &str,
    pointer: &str,
    value: &Value,
    cx: &mut Context<Editor>,
) -> Option<AnyElement> {
    let meta = schema::describe(pointer, key, value);
    let (label, dialog_title) = match schema::field_source(pointer, key, &meta) {
        schema::FieldSource::DriverLabel => return None,
        schema::FieldSource::Supplemental => ("补充释义", "参数补充释义"),
        schema::FieldSource::Untranslated => ("未释义", "未翻译参数"),
    };
    Some(source_marker(label, dialog_title, key, pointer, value, cx))
}

pub fn render_unmapped_children(
    editor: &mut Editor,
    object: &Value,
    parent_pointer: &str,
    known_keys: &[&str],
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> Vec<AnyElement> {
    schema::entries(object)
        .into_iter()
        .filter(|(key, value)| !known_keys.contains(&key.as_str()) && schema::has_content(value))
        .map(|(key, value)| {
            let pointer = schema::child_path(parent_pointer, &key);
            render_generic_row(editor, &key, value, &pointer, window, cx)
        })
        .collect()
}

fn source_marker(
    label: &'static str,
    dialog_title: &'static str,
    key: &str,
    pointer: &str,
    value: &Value,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let tooltip = format!(
        "原始参数：{key}\nJSON 路径：{pointer}\n当前值：{}",
        schema::format_preview(pointer, key, value)
    );
    let source_key = key.to_owned();
    let source_pointer = pointer.to_owned();
    Button::new(format!("field-source-{pointer}"))
        .label(if label == "补充释义" { "ⓘ" } else { "?" })
        .xsmall()
        .ghost()
        .tooltip(tooltip.clone())
        .on_click(cx.listener(move |this, _, window, cx| {
            if let Some(value) = this
                .profile()
                .and_then(|profile| profile.pointer(&source_pointer))
            {
                let details = schema::source_details(&source_key, &source_pointer, value);
                theme::open_help_dialog(dialog_title, details, window, cx);
            }
        }))
        .into_any_element()
}
