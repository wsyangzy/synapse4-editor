use gpui::{
    AnyElement, Context, IntoElement, ParentElement as _, StatefulInteractiveElement as _,
    Styled as _, Window, div, px, rgb,
};
use gpui_component::{
    Disableable as _, Sizable as _,
    button::{Button, ButtonVariants as _},
    slider::Slider,
    switch::Switch,
};
use serde_json::{Value, json};

use crate::{
    editor::Editor,
    panels::{generic_fields, mouse_visual},
    schema, theme,
};

const WIRELESS_RATES: &[u64] = &[125, 500, 1000, 2000, 4000, 8000];
const WIRED_RATES: &[u64] = &[125, 500, 1000];

pub fn render(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let mut left = Vec::new();
    let mut right = Vec::new();
    if crate::device::has_any_key(profile, &["dpi", "dpiStages"]) {
        left.push(render_dpi(editor, profile, window, cx));
    }
    left.push(theme::windows_properties_panel(
        "鼠标属性",
        &[("打开 Windows 鼠标属性", "main.cpl")],
        window,
        cx,
    ));
    if crate::device::has_any_key(
        profile,
        &["pollingRate", "pollingRateWireless", "inGamePollingRate"],
    ) {
        right.push(render_polling(editor, profile, window, cx));
    }
    let mut body = div()
        .flex()
        .flex_col()
        .gap_3()
        .child("创建新的灵敏度匹配校准。")
        .child(
            Button::new("mouse-sensitivity-calibration")
                .label("校准")
                .small()
                .primary()
                .disabled(true),
        )
        .child("将鼠标的灵敏度与另一个鼠标相匹配。");
    if let Some(value) = profile.get("selectedSensitivityMatcher") {
        let raw = value.as_str().unwrap_or_default().to_owned();
        let control = editor.render_inline_or_value(
            "/selectedSensitivityMatcher",
            if raw.is_empty() {
                "无".to_owned()
            } else {
                raw.clone()
            },
            raw,
            px(220.),
            window,
            cx,
        );
        body = body.child(control);
    }
    body = body.child(
        div()
            .text_color(rgb(theme::TEXT_MUTED))
            .child("新的灵敏度匹配校准由连接设备的驱动完成。"),
    );
    right.push(
        theme::driver_panel(
            "灵敏度匹配",
            None,
            None,
            None,
            body.into_any_element(),
            window,
            cx,
        )
        .into_any_element(),
    );
    theme::settings_columns(left, right, window).into_any_element()
}

fn render_dpi(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let enabled = profile
        .pointer("/dpiStages/enable")
        .and_then(Value::as_bool);
    let mut body = div().flex().flex_col().gap_4();
    if let Some(enabled) = enabled {
        body = body.child(
            Switch::new("dpi-stages-enabled")
                .checked(enabled)
                .small()
                .label("灵敏度等级")
                .on_click(cx.listener(|this, checked: &bool, window, cx| {
                    this.apply("/dpiStages/enable", json!(*checked), window, cx);
                })),
        );
    }
    let active_stage = profile
        .pointer("/dpiStages/active")
        .and_then(Value::as_u64)
        .and_then(|number| number.checked_sub(1))
        .and_then(|index| usize::try_from(index).ok())
        .and_then(|index| {
            profile
                .pointer(&format!("/dpiStages/stages/{index}"))
                .filter(|stage| stage.get("x").and_then(Value::as_f64).is_some())
                .map(|stage| (index, stage))
        });
    let (dpi_path, dpi) = active_stage
        .map(|(index, stage)| (format!("/dpiStages/stages/{index}"), stage))
        .or_else(|| profile.get("dpi").map(|dpi| ("/dpi".to_owned(), dpi)))
        .unwrap_or_else(|| ("/dpi".to_owned(), &Value::Null));
    let x = dpi.get("x").and_then(Value::as_f64);
    let y = dpi.get("y").and_then(Value::as_f64);
    let independent = if active_stage.is_some() {
        dpi.get("independent")
            .and_then(Value::as_bool)
            .unwrap_or(x != y)
    } else {
        editor.dpi_independent.unwrap_or(x != y)
    };
    if x.is_some() && y.is_some() {
        let target = dpi_path.clone();
        let is_stage = active_stage.is_some();
        body = body.child(
            Switch::new("dpi-independent")
                .checked(independent)
                .small()
                .label("独立设置 X/Y 轴")
                .on_click(cx.listener(move |this, checked: &bool, window, cx| {
                    this.commit_inline_edit(window, cx);
                    if is_stage {
                        if let Some(mut stage) = this
                            .profile()
                            .and_then(|profile| profile.pointer(&target))
                            .cloned()
                        {
                            stage["independent"] = json!(*checked);
                            if !checked && let Some(x) = stage.get("x").cloned() {
                                stage["y"] = x;
                            }
                            this.apply(&target, stage, window, cx);
                        }
                    } else {
                        this.dpi_independent = Some(*checked);
                        if !checked
                            && let Some(x) = this
                                .profile()
                                .and_then(|profile| profile.pointer("/dpi/x"))
                                .cloned()
                        {
                            this.apply("/dpi/x", x, window, cx);
                        }
                        cx.notify();
                    }
                })),
        );
    }
    let axes: &[(&str, &str)] = if independent || x.is_none() || y.is_none() {
        &[("x", "X 轴 DPI"), ("y", "Y 轴 DPI")]
    } else {
        &[("x", "DPI")]
    };
    for &(axis, label) in axes {
        if let Some(value) = dpi.get(axis).and_then(Value::as_f64) {
            let pointer = format!("{dpi_path}/{axis}");
            let input = editor.render_inline_or_value(
                &pointer,
                format!("{value:.0}"),
                value.to_string(),
                px(84.),
                window,
                cx,
            );
            let state =
                editor.numeric_slider(&pointer, value, (100., 35000., 100.), false, window, cx);
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .min_w_0()
                    .child(label)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .min_w_0()
                            .child(input)
                            .child(div().flex_1().min_w_0().child(Slider::new(&state))),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("100")
                            .child("35000"),
                    ),
            );
        }
    }
    if enabled == Some(true)
        && let Some(stages) = profile
            .pointer("/dpiStages/stages")
            .and_then(Value::as_array)
    {
        let active = profile.pointer("/dpiStages/active").and_then(Value::as_u64);
        for (index, stage) in stages.iter().enumerate() {
            let stage_number = index as u64 + 1;
            let mut row = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .flex_none()
                .min_w_0()
                .child(
                    theme::polling_box(
                        format!("dpi-stage-{index}"),
                        stage_number.to_string(),
                        active == Some(stage_number),
                    )
                    .flex_none()
                    .w(px(36.))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.apply("/dpiStages/active", json!(stage_number), window, cx);
                    })),
                );
            let stage_independent = stage
                .get("independent")
                .and_then(Value::as_bool)
                .unwrap_or_else(|| stage.get("x") != stage.get("y"));
            let stage_axes: &[&str] = if stage_independent {
                &["x", "y"]
            } else {
                &["x"]
            };
            for &axis in stage_axes {
                if let Some(value) = stage.get(axis).and_then(Value::as_u64) {
                    let pointer = format!("/dpiStages/stages/{index}/{axis}");
                    row = row
                        .child(if stage_independent {
                            axis.to_uppercase()
                        } else {
                            "DPI".to_owned()
                        })
                        .child(editor.render_inline_or_value(
                            &pointer,
                            value.to_string(),
                            value.to_string(),
                            px(84.),
                            window,
                            cx,
                        ));
                }
            }
            if let Some(visible) = stage.get("visible").and_then(Value::as_bool) {
                row = row.child(
                    Switch::new(format!("dpi-stage-visible-{index}"))
                        .checked(visible)
                        .small()
                        .label("参与切换")
                        .on_click(cx.listener(move |this, checked: &bool, window, cx| {
                            this.apply(
                                &format!("/dpiStages/stages/{index}/visible"),
                                json!(*checked),
                                window,
                                cx,
                            );
                        })),
                );
            }
            body = body.child(row);
        }
    }
    theme::driver_panel(
        "灵敏度",
        None,
        None,
        Some("鼠标移动的每英寸点数（DPI）值。".into()),
        body.into_any_element(),
        window,
        cx,
    )
    .into_any_element()
}

fn render_polling(
    _editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let mut body = div().flex().flex_col().gap_3();
    for (key, label, rates) in [
        ("pollingRateWireless", "无线轮询率", WIRELESS_RATES),
        ("pollingRate", "有线轮询率", WIRED_RATES),
    ] {
        if let Some(value) = profile.get(key).and_then(Value::as_u64) {
            body = body
                .child(label)
                .child(rate_choices(&format!("/{key}"), value, rates, cx));
        }
    }
    body = body.child(
        div()
            .text_color(rgb(theme::TEXT_MUTED))
            .child("轮询率越高，CPU 占用率越高，因此可能会影响帧率。"),
    );
    if let Some(enabled) = profile
        .pointer("/inGamePollingRate/state")
        .and_then(Value::as_u64)
    {
        body = body
            .child(
                Switch::new("smart-polling")
                    .checked(enabled == 1)
                    .small()
                    .label("轮询率智能切换")
                    .on_click(cx.listener(|this, checked: &bool, window, cx| {
                        this.apply(
                            "/inGamePollingRate/state",
                            json!(if *checked { 1 } else { 0 }),
                            window,
                            cx,
                        );
                    })),
            )
            .child("在全屏模式下运行游戏时更改轮询率。");
        for (key, label, rates) in [
            ("wireless", "游戏内无线轮询率", WIRELESS_RATES),
            ("wired", "游戏内有线轮询率", WIRED_RATES),
        ] {
            if let Some(value) = profile
                .pointer(&format!("/inGamePollingRate/{key}"))
                .and_then(Value::as_u64)
            {
                body = body.child(label).child(rate_choices(
                    &format!("/inGamePollingRate/{key}"),
                    value,
                    rates,
                    cx,
                ));
            }
        }
    }
    theme::driver_panel(
        "轮询率",
        None,
        None,
        Some("数据在一秒内的更新频率（Hz）。".into()),
        body.into_any_element(),
        window,
        cx,
    )
    .into_any_element()
}

fn rate_choices(
    pointer: &str,
    current: u64,
    rates: &[u64],
    cx: &mut Context<Editor>,
) -> AnyElement {
    div()
        .flex()
        .gap_2()
        .w_full()
        .min_w_0()
        .children(rates.iter().map(|&rate| {
            let pointer = pointer.to_owned();
            theme::polling_box(
                format!("rate-{pointer}-{rate}"),
                rate.to_string(),
                current == rate,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.apply(&pointer, json!(rate), window, cx);
            }))
        }))
        .into_any_element()
}

pub fn render_rotation(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> Option<AnyElement> {
    let rotation = profile
        .get("rotation")
        .filter(|value| schema::has_content(value))?;
    let enabled = rotation
        .get("isEnabled")
        .and_then(Value::as_bool)
        .map(|enabled| {
            Switch::new("rotation-enabled")
                .checked(enabled)
                .small()
                .on_click(cx.listener(|this, checked: &bool, window, cx| {
                    this.apply("/rotation/isEnabled", json!(*checked), window, cx);
                }))
                .into_any_element()
        });
    let (angle, control) = if let Some(value) = rotation.get("value").and_then(Value::as_f64) {
        let state =
            editor.numeric_slider("/rotation/value", value, (-44., 44., 1.), false, window, cx);
        let current = state.read(cx).value().start();
        let control = div()
            .flex()
            .flex_col()
            .w_full()
            .gap_3()
            .child(
                div()
                    .text_color(rgb(theme::RAZER_GREEN))
                    .child(format!("{current:.0}°")),
            )
            .child(Slider::new(&state))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_color(rgb(theme::TEXT_SECONDARY))
                    .child("-44°")
                    .child("44°"),
            )
            .into_any_element();
        (current, control)
    } else {
        (
            0.,
            generic_fields::render_generic_row(
                editor,
                "rotation",
                rotation,
                "/rotation",
                window,
                cx,
            ),
        )
    };
    let body = div()
        .flex()
        .flex_col()
        .gap_4()
        .min_w_0()
        .child(
            div()
                .relative()
                .flex_none()
                .w(px(220.))
                .h(px(210.))
                .mx_auto()
                .child(mouse_visual::render(angle, false)),
        )
        .child(control);
    Some(
        theme::driver_panel(
            "旋转",
            enabled,
            None,
            Some("旋转鼠标的角度，以便适应你的鼠标抓握方式。".into()),
            body.into_any_element(),
            window,
            cx,
        )
        .into_any_element(),
    )
}
