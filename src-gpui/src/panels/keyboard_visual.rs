use std::collections::HashSet;

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, linear_color_stop, linear_gradient,
    prelude::FluentBuilder as _, px, relative, rgb, rgba,
};
use gpui_component::{
    Disableable as _, Sizable as _,
    button::{Button, ButtonVariants as _},
    slider::Slider,
};
use serde_json::{Value, json};

use crate::{editor::Editor, schema, theme};

/// 兼容早期编辑器使用的键名，写回时保留导出中已有的 inputID。
pub fn canonical_key(id: &str) -> &str {
    match id {
        "KEY_ESCAPE" => "KEY_ESC",
        "KEY_OEM_3" => "KEY_TILDE",
        "KEY_MINUS" => "KEY_HYPEN",
        "KEY_LBRACKET" => "KEY_OPEN_SQUARE_BRACKET",
        "KEY_RBRACKET" => "KEY_CLOSE_SQUARE_BRACKET",
        "KEY_CAPSLOCK" => "KEY_CAPS_LOCK",
        "KEY_LSHIFT" => "KEY_LEFT_SHIFT",
        "KEY_RSHIFT" => "KEY_RIGHT_SHIFT",
        "KEY_LCTRL" => "KEY_LEFT_CTRL",
        "KEY_RCTRL" => "KEY_RIGHT_CTRL",
        "KEY_LALT" => "KEY_LEFT_ALT",
        "KEY_RALT" => "KEY_RIGHT_ALT",
        "KEY_PAGEUP" => "KEY_PAGE_UP",
        "KEY_PAGEDOWN" => "KEY_PAGE_DOWN",
        "KEY_PRINTSCREEN" => "KEY_PRINT_SCREEN",
        "KEY_SCROLLLOCK" => "KEY_SCROLL_LOCK",
        "KEY_MENU" => "KEY_APPLICATION",
        "KEY_UP" => "KEY_UP_ARROW",
        "KEY_DOWN" => "KEY_DOWN_ARROW",
        "KEY_LEFT" => "KEY_LEFT_ARROW",
        "KEY_RIGHT" => "KEY_RIGHT_ARROW",
        other => other,
    }
}

fn configurable_key(id: &str) -> bool {
    !matches!(id, "" | "KEY_LWIN" | "KEY_FN")
}

pub fn visible_key_ids() -> Vec<String> {
    TKL_ROWS
        .iter()
        .flat_map(|row| row.iter())
        .filter(|(id, _, _)| configurable_key(id))
        .map(|(id, _, _)| canonical_key(id).to_owned())
        .collect()
}

/// 返回当前选中键在 `/mappings` 中的数组下标与子 `mapping[]` 中目标配置下标。
/// 优先命中包含磁轴参数的子项，再回退到键盘输出项。
pub fn locate_key_mapping(
    profile: &Value,
    input_id: &str,
    hypershift: bool,
) -> Option<(usize, usize)> {
    let items = profile.get("mappings")?.as_array()?;
    let entry_idx = items.iter().position(|item| {
        item.get("inputID")
            .and_then(Value::as_str)
            .map(canonical_key)
            == Some(canonical_key(input_id))
            && item
                .get("isHyperShift")
                .and_then(Value::as_bool)
                .unwrap_or(false)
                == hypershift
    })?;
    let sub_list = items[entry_idx].get("mapping")?.as_array()?;
    let sub_idx = sub_list
        .iter()
        .position(|m| m.get("rapidTrigger").is_some() || m.get("actuationPoint").is_some())
        .or_else(|| {
            sub_list
                .iter()
                .position(|m| m.get("outputType").and_then(Value::as_str) == Some("keyboardGroup"))
        })
        .unwrap_or(0);
    Some((entry_idx, sub_idx))
}

pub fn key_mapping<'a>(profile: &'a Value, id: &str, hypershift: bool) -> Option<&'a Value> {
    let (entry, sub) = locate_key_mapping(profile, id, hypershift)?;
    profile.pointer(&format!("/mappings/{entry}/mapping/{sub}"))
}

pub fn parameter_value<'a>(
    profile: &'a Value,
    pointer: &str,
    hypershift: bool,
) -> Option<&'a Value> {
    let (key, suffix) = pointer.strip_prefix("/keyboard/")?.split_once('/')?;
    key_mapping(profile, key, hypershift)?.pointer(&format!("/{suffix}"))
}

fn default_actuation(profile: &Value) -> Value {
    let make = profile
        .pointer("/actuationPoint/0")
        .and_then(Value::as_f64)
        .unwrap_or(1.2);
    let reset = profile
        .pointer("/actuationPoint/1")
        .and_then(Value::as_f64)
        .unwrap_or(make);
    json!({"0": schema::mm_to_raw_actuation(make), "1": schema::mm_to_raw_actuation(reset)})
}

pub fn actuation_raw(profile: &Value, id: &str, hypershift: bool) -> f64 {
    key_mapping(profile, id, hypershift)
        .and_then(|mapping| mapping.pointer("/actuationPoint/0"))
        .and_then(Value::as_f64)
        .unwrap_or_else(|| default_actuation(profile)["0"].as_f64().unwrap())
}

pub fn rapid_trigger<'a>(profile: &'a Value, id: &str, hypershift: bool) -> Option<&'a Value> {
    key_mapping(profile, id, hypershift)?
        .get("rapidTrigger")
        .filter(|rt| rt.is_object())
}

/// 只在用户修改时补全默认键位，单纯查看不会改变文件或撤销历史。
pub fn ensure_key_mapping(
    profile: &mut Value,
    id: &str,
    hypershift: bool,
) -> Option<(usize, usize)> {
    let defaults = default_actuation(profile);
    if let Some((entry, sub)) = locate_key_mapping(profile, id, hypershift) {
        let mappings = profile["mappings"][entry]["mapping"].as_array_mut()?;
        if mappings.is_empty() {
            mappings.push(json!({"outputType": "keyboardGroup", "keyboardGroup": {}}));
        }
        let mapping = mappings.get_mut(sub)?.as_object_mut()?;
        let points = mapping.entry("actuationPoint").or_insert(Value::Null);
        match points {
            Value::Null => *points = defaults,
            Value::Object(fields) => {
                for field in ["0", "1"] {
                    if !fields.get(field).is_some_and(Value::is_number) {
                        fields.insert(field.into(), defaults[field].clone());
                    }
                }
            }
            Value::Array(values) => {
                for (index, field) in ["0", "1"].into_iter().enumerate() {
                    if values.len() <= index {
                        values.push(defaults[field].clone());
                    } else if !values[index].is_number() {
                        values[index] = defaults[field].clone();
                    }
                }
            }
            _ => return None,
        }
        return Some((entry, sub));
    }
    let mappings = profile
        .as_object_mut()?
        .entry("mappings")
        .or_insert_with(|| json!([]))
        .as_array_mut()?;
    // 缺少子 mapping 的已有按键也沿用原 inputID 和其他输出信息。
    let existing = mappings.iter().position(|item| {
        item.get("inputID")
            .and_then(Value::as_str)
            .map(canonical_key)
            == Some(canonical_key(id))
            && item
                .get("isHyperShift")
                .and_then(Value::as_bool)
                .unwrap_or(false)
                == hypershift
    });
    let entry = existing.unwrap_or(mappings.len());
    if existing.is_none() {
        mappings.push(json!({
            "inputID": canonical_key(id), "inputType": "AnalogInput", "isHyperShift": hypershift,
            "outputType": "keyboardGroup"
        }));
    }
    // 非数组的已有 mapping 交由原始配置处理，避免补默认值时覆盖未知结构。
    if mappings[entry]
        .get("mapping")
        .is_some_and(|value| !value.is_null())
    {
        return None;
    }
    mappings[entry]["mapping"] = json!([
        {"outputType": "keyboardGroup", "keyboardGroup": {}, "actuationPoint": defaults},
        {"outputType": "defaultGroup", "isDefault": false, "isHyperShift": hypershift,
         "actuationPoint": defaults}
    ]);
    Some((entry, 0))
}

const TKL_ROWS: &[&[(&str, &str, f32)]] = &[
    &[
        ("KEY_ESCAPE", "ESC", 1.0),
        ("", "", 1.0),
        ("KEY_F1", "F1", 1.0),
        ("KEY_F2", "F2", 1.0),
        ("KEY_F3", "F3", 1.0),
        ("KEY_F4", "F4", 1.0),
        ("", "", 0.5),
        ("KEY_F5", "F5", 1.0),
        ("KEY_F6", "F6", 1.0),
        ("KEY_F7", "F7", 1.0),
        ("KEY_F8", "F8", 1.0),
        ("", "", 0.5),
        ("KEY_F9", "F9", 1.0),
        ("KEY_F10", "F10", 1.0),
        ("KEY_F11", "F11", 1.0),
        ("KEY_F12", "F12", 1.0),
        ("", "", 0.4),
        ("KEY_PRINTSCREEN", "PRT SC", 1.0),
        ("KEY_SCROLLLOCK", "SCR LK", 1.0),
        ("KEY_PAUSE", "PAUSE", 1.0),
    ],
    &[
        ("KEY_OEM_3", "`", 1.0),
        ("KEY_1", "1", 1.0),
        ("KEY_2", "2", 1.0),
        ("KEY_3", "3", 1.0),
        ("KEY_4", "4", 1.0),
        ("KEY_5", "5", 1.0),
        ("KEY_6", "6", 1.0),
        ("KEY_7", "7", 1.0),
        ("KEY_8", "8", 1.0),
        ("KEY_9", "9", 1.0),
        ("KEY_0", "0", 1.0),
        ("KEY_MINUS", "-", 1.0),
        ("KEY_EQUAL", "=", 1.0),
        ("KEY_BACKSPACE", "←", 2.0),
        ("", "", 0.4),
        ("KEY_INSERT", "INS", 1.0),
        ("KEY_HOME", "HOME", 1.0),
        ("KEY_PAGEUP", "PG UP", 1.0),
    ],
    &[
        ("KEY_TAB", "TAB", 1.5),
        ("KEY_Q", "Q", 1.0),
        ("KEY_W", "W", 1.0),
        ("KEY_E", "E", 1.0),
        ("KEY_R", "R", 1.0),
        ("KEY_T", "T", 1.0),
        ("KEY_Y", "Y", 1.0),
        ("KEY_U", "U", 1.0),
        ("KEY_I", "I", 1.0),
        ("KEY_O", "O", 1.0),
        ("KEY_P", "P", 1.0),
        ("KEY_LBRACKET", "[", 1.0),
        ("KEY_RBRACKET", "]", 1.0),
        ("KEY_BACKSLASH", "\\", 1.5),
        ("", "", 0.4),
        ("KEY_DELETE", "DEL", 1.0),
        ("KEY_END", "END", 1.0),
        ("KEY_PAGEDOWN", "PG DN", 1.0),
    ],
    &[
        ("KEY_CAPSLOCK", "CAPS", 1.75),
        ("KEY_A", "A", 1.0),
        ("KEY_S", "S", 1.0),
        ("KEY_D", "D", 1.0),
        ("KEY_F", "F", 1.0),
        ("KEY_G", "G", 1.0),
        ("KEY_H", "H", 1.0),
        ("KEY_J", "J", 1.0),
        ("KEY_K", "K", 1.0),
        ("KEY_L", "L", 1.0),
        ("KEY_SEMICOLON", ";", 1.0),
        ("KEY_APOSTROPHE", "'", 1.0),
        ("KEY_ENTER", "ENTER", 2.25),
        ("", "", 3.4),
    ],
    &[
        ("KEY_LSHIFT", "SHIFT", 2.25),
        ("KEY_Z", "Z", 1.0),
        ("KEY_X", "X", 1.0),
        ("KEY_C", "C", 1.0),
        ("KEY_V", "V", 1.0),
        ("KEY_B", "B", 1.0),
        ("KEY_N", "N", 1.0),
        ("KEY_M", "M", 1.0),
        ("KEY_COMMA", ",", 1.0),
        ("KEY_PERIOD", ".", 1.0),
        ("KEY_SLASH", "/", 1.0),
        ("KEY_RSHIFT", "SHIFT", 2.75),
        ("", "", 1.4),
        ("KEY_UP", "↑", 1.0),
        ("", "", 1.0),
    ],
    &[
        ("KEY_LCTRL", "CTRL", 1.25),
        ("KEY_LWIN", "WIN", 1.25),
        ("KEY_LALT", "ALT", 1.25),
        ("KEY_SPACEBAR", "SPACE", 6.25),
        ("KEY_RALT", "ALT", 1.25),
        ("KEY_FN", "FN", 1.25),
        ("KEY_MENU", "MENU", 1.25),
        ("KEY_RCTRL", "CTRL", 1.25),
        ("", "", 0.4),
        ("KEY_LEFT", "←", 1.0),
        ("KEY_DOWN", "↓", 1.0),
        ("KEY_RIGHT", "→", 1.0),
    ],
];

pub fn render(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let viewport = window.viewport_size();
    let compact = viewport.width < px(1180.) || viewport.height < px(700.);
    let key_width = if compact { 32.0 } else { 38.0 };
    let key_height = if compact { 36.0 } else { 42.0 };
    let frame_padding = if compact { 8.0 } else { 12.0 };
    let keyboard_width = TKL_ROWS
        .iter()
        .map(|row| row.iter().map(|(_, _, units)| units).sum::<f32>() * (key_width + 4.0) - 4.0)
        .fold(0.0, f32::max)
        + frame_padding * 2.0
        + 2.0;
    let hypershift = editor.kb_hypershift;
    let selected_keys = editor.kb_selected_keys.clone();
    let snap_keys: HashSet<&str> = profile
        .get("snapTap")
        .filter(|snap| snap.get("isEnabled").and_then(Value::as_bool) == Some(true))
        .and_then(|snap| snap.get("keyList"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|pair| [pair.get("key1"), pair.get("key2")])
        .flatten()
        .filter_map(Value::as_str)
        .map(canonical_key)
        .collect();

    let rows = TKL_ROWS
        .iter()
        .enumerate()
        .map(|(row_idx, keys)| {
            let caps = keys
                .iter()
                .map(|&(id, label, units)| {
                    let id = canonical_key(id);
                    let configurable = configurable_key(id);
                    let is_sel = selected_keys
                        .iter()
                        .any(|selected| canonical_key(selected) == id);
                    let is_snap = snap_keys.contains(id);
                    let is_rapid = rapid_trigger(profile, id, hypershift).is_some();
                    let configured = key_mapping(profile, id, hypershift)
                        .and_then(|mapping| mapping.pointer("/actuationPoint/0"))
                        .is_some_and(Value::is_number);
                    let key_id = id.to_owned();
                    let w = px(units * (key_width + 4.0) - 4.0);
                    if id.is_empty() {
                        return div().w(w).h(px(key_height)).flex_none().into_any_element();
                    }
                    div()
                        .id(format!("kb-cap-{row_idx}-{id}"))
                        .relative()
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .w(w)
                        .h(px(key_height))
                        .flex_none()
                        .rounded(px(4.))
                        .border_1()
                        .border_b_2()
                        .border_color(rgb(if is_sel {
                            theme::RAZER_GREEN
                        } else {
                            theme::BORDER_STRONG
                        }))
                        .bg(rgb(if configured || is_rapid {
                            0x285f1b
                        } else {
                            theme::BG_PANEL
                        }))
                        .when(is_rapid, |cap| {
                            cap.bg(linear_gradient(
                                90.,
                                linear_color_stop(rgb(0x285f1b), 0.2),
                                linear_color_stop(rgb(0x714314), 0.8),
                            ))
                        })
                        .when(configurable, |cap| {
                            cap.cursor_pointer()
                                .hover(|s| s.border_color(rgb(theme::RAZER_GREEN)))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.toggle_keyboard_key(key_id.clone(), window, cx);
                                }))
                        })
                        .child(
                            div()
                                .relative()
                                .max_w_full()
                                .truncate()
                                .text_center()
                                .font_family("Cascadia Mono")
                                .text_size(px(10.))
                                .font_weight(if configurable {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(rgb(if configurable {
                                    theme::TEXT_PRIMARY
                                } else {
                                    theme::TEXT_MUTED
                                }))
                                .child(label),
                        )
                        .when(configurable, |cap| {
                            cap.child(
                                div()
                                    .relative()
                                    .font_family("Cascadia Mono")
                                    .text_size(px(9.))
                                    .text_color(rgb(if is_rapid {
                                        theme::CURVE_AMBER
                                    } else {
                                        theme::RAZER_GREEN
                                    }))
                                    .child(format!(
                                        "{:.1}",
                                        schema::raw_actuation_to_mm(actuation_raw(
                                            profile, id, hypershift
                                        ))
                                    )),
                            )
                        })
                        .when(is_snap, |cap| {
                            cap.child(
                                div()
                                    .relative()
                                    .text_size(px(8.))
                                    .text_color(rgb(theme::CURVE_AMBER))
                                    .child("SNAP"),
                            )
                        })
                        .into_any_element()
                })
                .collect::<Vec<_>>();
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(4.))
                .when(row_idx == 0, |row| row.mb(px(10.)))
                .children(caps)
        })
        .collect::<Vec<_>>();

    let all_keys = visible_key_ids();
    let select_all = all_keys.clone();
    let selection_actions = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1()
        .child(
            div()
                .text_size(px(10.5))
                .text_color(rgb(theme::TEXT_MUTED))
                .child(format!("已选 {} 个键位", selected_keys.len())),
        )
        .child(
            Button::new("kb-select-all")
                .label("选择所有键")
                .xsmall()
                .ghost()
                .disabled(all_keys.iter().all(|key| {
                    selected_keys
                        .iter()
                        .any(|selected| canonical_key(selected) == key)
                }))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.set_keyboard_selection(select_all.clone(), window, cx);
                })),
        )
        .child(
            Button::new("kb-clear-selection")
                .label("取消选择所有键")
                .xsmall()
                .ghost()
                .disabled(selected_keys.is_empty())
                .on_click(cx.listener(|this, _, window, cx| {
                    this.set_keyboard_selection(Vec::new(), window, cx);
                })),
        );

    let layer_switch = theme::pill_track()
        .child(
            theme::pill_item("kb-layer-normal", "标准", !hypershift).on_click(cx.listener(
                |this, _, window, cx| {
                    this.set_keyboard_layer(false, window, cx);
                },
            )),
        )
        .child(
            theme::pill_item("kb-layer-hs", "Hypershift", hypershift).on_click(cx.listener(
                |this, _, window, cx| {
                    this.set_keyboard_layer(true, window, cx);
                },
            )),
        );

    let actuation_controls = render_actuation_controls(editor, profile, window, cx);
    div()
        .flex()
        .flex_col()
        .items_center()
        .w_full()
        .min_w_0()
        .gap(px(if compact { 8.0 } else { 12.0 }))
        .py_4()
        .flex_none()
        .child(
            div()
                .id("keyboard-diagram-scroll")
                .w_full()
                .min_w_0()
                .overflow_x_scroll()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .w(px(keyboard_width))
                        .flex_none()
                        .mx_auto()
                        .gap(px(4.))
                        .p(px(frame_padding))
                        .rounded(px(7.))
                        .border_1()
                        .border_color(rgb(theme::BORDER_STRONG))
                        .bg(rgb(theme::BG_PANEL))
                        .children(rows)
                        .child(actuation_controls),
                ),
        )
        .child(div().text_size(px(10.5)).text_color(rgb(theme::TEXT_MUTED))
            .child("绿色边框表示已选键位，绿色底色表示已保存行程，橙绿色表示快速触发，SNAP 标记表示 Snap Tap 键位。"))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_center()
                .gap_4()
                .w_full()
                .pt_3()
                .child(selection_actions)
                .child(layer_switch),
        )
        .into_any_element()
}

/// 行程调节直接嵌入键盘边框内，与键帽数值和选中状态保持同一区域。
fn render_actuation_controls(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let selected = editor.kb_selected_keys.first().cloned();
    let control = selected.as_ref().map(|key| {
        let path = format!("/keyboard/{key}/actuationPoint/0");
        let raw = actuation_raw(profile, key, editor.kb_hypershift);
        let state = editor.numeric_slider(&path, raw, (0.1, 4.0, 0.1), true, window, cx);
        let mm = 4.1 - state.read(cx).value().start();
        let fraction = ((mm - 0.1) / 3.9).clamp(0.0, 1.0);
        div()
            .flex()
            .items_center()
            .justify_center()
            .gap_4()
            .child(
                div()
                    .font_family("Cascadia Mono")
                    .text_color(rgb(theme::RAZER_GREEN))
                    .child(format!("{mm:.1} mm")),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .child(div().text_color(rgb(theme::TEXT_MUTED)).child("0.1 mm"))
                    .child(
                        div()
                            .relative()
                            .w(px(24.))
                            .h(px(150.))
                            // 填充放在交互控件下方，沿按下方向从顶部延伸到滑块。
                            .child(
                                div()
                                    .absolute()
                                    .left(px(10.))
                                    .top_0()
                                    .w(px(4.))
                                    .h_full()
                                    .rounded_full()
                                    .bg(rgb(theme::BORDER_STRONG)),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .left(px(10.))
                                    .top_0()
                                    .w(px(4.))
                                    .h(relative(fraction))
                                    .rounded_full()
                                    .bg(rgb(theme::RAZER_GREEN)),
                            )
                            .child(
                                Slider::new(&state)
                                    .vertical()
                                    .h(px(150.))
                                    .bg(rgba(0x00000000))
                                    .text_color(rgb(theme::RAZER_GREEN)),
                            ),
                    )
                    .child(div().text_color(rgb(theme::TEXT_MUTED)).child("4.0 mm")),
            )
    });
    let note = match &selected {
        Some(key) => format!(
            "触发行程 · 当前显示 {} 的数值（mm）",
            schema::clean_key_name(key)
        ),
        None => "在键盘中选择需要设置的键位。".to_owned(),
    };
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_3()
        .mt_3()
        .pt_3()
        .border_t_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .text_size(px(11.))
        .child(div().text_color(rgb(theme::TEXT_SECONDARY)).child(note))
        .when_some(control, |body, control| body.child(control))
        .into_any_element()
}
