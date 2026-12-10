use gpui::{
    AnyElement, Context, IntoElement, ParentElement as _, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px, rgb,
};
use gpui_component::{
    Disableable as _, Sizable as _, checkbox::Checkbox, slider::Slider, switch::Switch,
};
use serde_json::{Value, json};

use crate::{
    editor::Editor,
    panels::{generic_fields, keyboard_competitive, keyboard_visual},
    schema, theme,
};

const KB_POLLING_RATES: &[u64] = &[125, 250, 500, 1000, 2000, 4000, 8000];

/// 渲染键盘「自定义」区右侧的轮询率与开关死区卡片（按字段存在性显隐）。
pub fn render_polling_and_deadzone(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> Vec<AnyElement> {
    let mut cards = Vec::new();

    if let Some(rate) = profile.get("pollingRate").and_then(Value::as_u64) {
        let boxes = KB_POLLING_RATES.iter().map(|&hz| {
            theme::polling_box(format!("kb-hz-{hz}"), hz.to_string(), rate == hz).on_click(
                cx.listener(move |this, _, window, cx| {
                    this.apply("/pollingRate", json!(hz), window, cx);
                }),
            )
        });
        let body = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().flex().flex_wrap().gap_1().children(boxes))
            .child(
                div()
                    .text_size(px(10.5))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("更高的轮询率会导致更高的 CPU 使用率，从而可能影响帧率。"),
            );
        cards.push(
            theme::driver_panel(
                "有线轮询率",
                None,
                Some(
                    div()
                        .font_family("Cascadia Mono")
                        .text_size(px(11.5))
                        .text_color(rgb(theme::RAZER_GREEN))
                        .child(format!("{rate} Hz"))
                        .into_any_element(),
                ),
                Some("数据在一秒内的更新频率 (Hz)。".into()),
                body.into_any_element(),
                window,
                cx,
            )
            .into_any_element(),
        );
    }
    if let Some(rate) = profile
        .get("pollingRate")
        .filter(|value| schema::has_content(value))
        .filter(|value| value.as_u64().is_none())
    {
        cards.push(
            theme::driver_panel(
                "有线轮询率",
                None,
                None,
                None,
                generic_fields::render_generic_row(
                    editor,
                    "pollingRate",
                    rate,
                    "/pollingRate",
                    window,
                    cx,
                ),
                window,
                cx,
            )
            .into_any_element(),
        );
    }

    if let Some(dz) = profile
        .pointer("/bottomDeadzone/value")
        .filter(|value| schema::has_content(value))
        .and_then(Value::as_str)
    {
        let current = dz.to_owned();
        let track =
            theme::pill_track().children(schema::DEADZONE_OPTIONS.iter().map(|&(k, label)| {
                let active = current.eq_ignore_ascii_case(k);
                theme::pill_item(format!("dz-{k}"), label, active).on_click(cx.listener(
                    move |this, _, window, cx| {
                        this.apply("/bottomDeadzone/value", json!(k), window, cx);
                    },
                ))
            }));
        let extras = generic_fields::render_unmapped_children(
            editor,
            profile.get("bottomDeadzone").unwrap_or(&Value::Null),
            "/bottomDeadzone",
            &["value"],
            window,
            cx,
        );
        let body = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().flex().child(track))
            .children(extras)
            .into_any_element();
        cards.push(
            theme::driver_panel(
                "开关的死区",
                None,
                Some(
                    div()
                        .font_family("Cascadia Mono")
                        .text_size(px(11.))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(format!("{} ({current})", schema::deadzone_label(&current)))
                        .into_any_element(),
                ),
                Some("调整死区，使开关在完全按下时反应更灵敏或更稳定。".into()),
                body,
                window,
                cx,
            )
            .into_any_element(),
        );
    }
    if let Some(deadzone) = profile
        .get("bottomDeadzone")
        .filter(|value| schema::has_content(value))
        && deadzone.pointer("/value").and_then(Value::as_str).is_none()
    {
        if deadzone.is_object() || deadzone.is_array() {
            let extras = generic_fields::render_unmapped_children(
                editor,
                deadzone,
                "/bottomDeadzone",
                &[],
                window,
                cx,
            );
            if !extras.is_empty() {
                cards.push(
                    theme::driver_panel(
                        "开关的死区",
                        None,
                        None,
                        None,
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .children(extras)
                            .into_any_element(),
                        window,
                        cx,
                    )
                    .into_any_element(),
                );
            }
        } else {
            cards.push(
                theme::driver_panel(
                    "开关的死区",
                    None,
                    None,
                    None,
                    generic_fields::render_generic_row(
                        editor,
                        "bottomDeadzone",
                        deadzone,
                        "/bottomDeadzone",
                        window,
                        cx,
                    ),
                    window,
                    cx,
                )
                .into_any_element(),
            );
        }
    }

    cards
}

/// 与驱动保持上方键盘、下方双列设置的顺序，逐键开关支持默认键位与多选。
pub fn render_trigger_section(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let keyboard = keyboard_visual::render(editor, profile, window, cx);
    let left_profile = json!({"snapTap": profile.get("snapTap"), "singleKeySnapTap": profile.get("singleKeySnapTap")});
    let right_profile = json!({"dualKeypressPriority": profile.get("dualKeypressPriority")});
    let left = keyboard_competitive::render_competitive_cards(editor, &left_profile, window, cx);
    let mut right = Vec::new();
    let selected_keys = editor.kb_selected_keys.clone();
    let enabled_count = selected_keys
        .iter()
        .filter(|key| keyboard_visual::rapid_trigger(profile, key, editor.kb_hypershift).is_some())
        .count();
    let selected_label = selected_keys
        .iter()
        .take(6)
        .map(|key| schema::clean_key_name(key))
        .collect::<Vec<_>>()
        .join("、");
    let mut selection_note = if selected_keys.is_empty() {
        "在上方键盘中选择需要设置的键位。".to_owned()
    } else {
        format!(
            "已选 {selected_label}{}，行程与快速触发开关应用于当前层的 {} 个所选键位。",
            if selected_keys.len() > 6 { "等" } else { "" },
            selected_keys.len()
        )
    };
    if let Some(first) = selected_keys.first() {
        let first_raw = keyboard_visual::actuation_raw(profile, first, editor.kb_hypershift);
        let first_rt = keyboard_visual::rapid_trigger(profile, first, editor.kb_hypershift);
        if selected_keys.iter().skip(1).any(|key| {
            keyboard_visual::actuation_raw(profile, key, editor.kb_hypershift) != first_raw
                || keyboard_visual::rapid_trigger(profile, key, editor.kb_hypershift) != first_rt
        }) {
            selection_note.push_str(&format!(
                " 参数存在差异，当前显示 {} 的值。",
                schema::clean_key_name(first)
            ));
        }
    }
    let mut rapid_body = div().flex().flex_col().gap_3().flex_none();
    if enabled_count > 0 && enabled_count < selected_keys.len() {
        rapid_body = rapid_body.child(format!(
            "所选键位中 {enabled_count} 个已开启快速触发。打开开关可统一开启。"
        ));
        rapid_body = rapid_body.child("灵敏度调整应用于已开启快速触发的所选键位。");
    }
    if let Some(key) = selected_keys.first() {
        if let Some(rt) = keyboard_visual::rapid_trigger(profile, key, editor.kb_hypershift) {
            let independent = rt
                .get("isEnableUpStroke")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let pointer = format!(
                "/keyboard/{}/rapidTrigger",
                keyboard_visual::canonical_key(key)
            );
            let path = format!("{pointer}/makeSensitivity");
            rapid_body = rapid_body.child(render_sensitivity_slider(
                editor,
                &path,
                if independent {
                    "下击灵敏度"
                } else {
                    "灵敏度"
                },
                rt.get("makeSensitivity")
                    .and_then(Value::as_f64)
                    .unwrap_or(4.0),
                window,
                cx,
            ));
            let path = format!("{pointer}/isEnableUpStroke");
            rapid_body = rapid_body.child(
                Checkbox::new("kb-independent-sensitivity")
                    .checked(independent)
                    .label("独立的上收/下击灵敏度")
                    .on_click(cx.listener(move |this, checked: &bool, window, cx| {
                        this.apply_keyboard_parameter(&path, json!(*checked), cx);
                        this.sync_widget_states(window, cx);
                    })),
            );
            if independent {
                let path = format!("{pointer}/breakSensitivity");
                rapid_body = rapid_body.child(render_sensitivity_slider(
                    editor,
                    &path,
                    "上收灵敏度",
                    rt.get("breakSensitivity")
                        .and_then(Value::as_f64)
                        .unwrap_or(4.0),
                    window,
                    cx,
                ));
            }
        } else {
            rapid_body = rapid_body.child("开启快速触发后可调节此键位的灵敏度。");
        }
    } else {
        rapid_body = rapid_body.child("在上方键盘中选择需要设置的键位。");
    }
    let rapid_switch = Switch::new("kb-rapid-trigger-status")
        .checked(!selected_keys.is_empty() && enabled_count == selected_keys.len())
        .small()
        .disabled(selected_keys.is_empty())
        .on_click(cx.listener(|this, checked: &bool, window, cx| {
            this.set_keyboard_rapid_trigger(*checked, window, cx);
        }));
    right.push(
        theme::driver_panel(
            "快速触发",
            Some(rapid_switch.into_any_element()),
            None,
            Some("根据移动方向触发和重置按键。".into()),
            rapid_body.into_any_element(),
            window,
            cx,
        )
        .into_any_element(),
    );
    if let Some(enabled) = profile
        .get("continuousRapidTrigger")
        .and_then(Value::as_bool)
    {
        let switch = Switch::new("kb-continuous-rt")
            .checked(enabled)
            .small()
            .on_click(cx.listener(|this, checked: &bool, window, cx| {
                this.apply("/continuousRapidTrigger", json!(*checked), window, cx);
            }));
        right.push(
            theme::driver_panel(
                "连续快速触发",
                Some(switch.into_any_element()),
                None,
                Some("统一控制所有已开启快速触发的键位。".into()),
                div()
                    .child(
                        "启用后，在向下按键时激活触发，并在按键复位时重置。此开关作用于整个配置。",
                    )
                    .into_any_element(),
                window,
                cx,
            )
            .into_any_element(),
        );
    }
    right.extend(keyboard_competitive::render_competitive_cards(
        editor,
        &right_profile,
        window,
        cx,
    ));
    div()
        .flex()
        .flex_col()
        .gap_4()
        .w_full()
        .min_w_0()
        .flex_none()
        .child(keyboard)
        .child(
            div()
                .text_size(px(12.))
                .text_color(rgb(theme::TEXT_SECONDARY))
                .child(selection_note),
        )
        .child(theme::settings_columns(left, right, window))
        .into_any_element()
}

fn render_sensitivity_slider(
    editor: &mut Editor,
    pointer: &str,
    title: &str,
    raw: f64,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let state = editor.rapid_trigger_slider(pointer, raw, window, cx);
    let mm = 1.1 - f64::from(state.read(cx).value().start());
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_3()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(title.to_owned())
                .child(
                    div()
                        .text_color(rgb(theme::CURVE_AMBER))
                        .child(format!("{mm:.1} mm")),
                ),
        )
        .child(Slider::new(&state))
        .child(
            div()
                .flex()
                .justify_between()
                .text_color(rgb(theme::TEXT_MUTED))
                .child("1.0 mm (低)")
                .child("0.1 mm (高)"),
        )
        .when(mm < 0.4, |body| {
            body.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(theme::CURVE_AMBER))
                    .child("低于 0.4 mm 的灵敏度可能增加误触几率。"),
            )
        })
        .into_any_element()
}
