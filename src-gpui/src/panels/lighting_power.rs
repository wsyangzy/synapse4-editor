use gpui::{
    AnyElement, Context, IntoElement, ParentElement as _, StatefulInteractiveElement as _,
    Styled as _, Window, div, px, rgb,
};
use gpui_component::{
    Sizable as _,
    button::{Button, ButtonVariants as _},
    checkbox::Checkbox,
    color_picker::ColorPicker,
    menu::{DropdownMenu as _, PopupMenuItem},
    slider::Slider,
    switch::Switch,
};
use serde_json::{Value, json};

use crate::{
    editor::Editor,
    panels::{drawers, generic_fields},
    schema, theme,
};

pub fn render(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let mut left = Vec::new();
    let mut right = Vec::new();

    if let Some(brightness) = profile
        .get("brightness")
        .filter(|value| schema::has_content(value))
    {
        let (pointer, value) = if brightness.is_number() {
            ("/brightness", brightness.as_f64())
        } else {
            (
                "/brightness/value",
                brightness.get("value").and_then(Value::as_f64),
            )
        };
        let enabled = brightness
            .get("isEnabled")
            .and_then(Value::as_bool)
            .map(|enabled| {
                Switch::new("brightness-enabled")
                    .checked(enabled)
                    .small()
                    .on_click(cx.listener(|this, checked: &bool, window, cx| {
                        this.apply("/brightness/isEnabled", json!(*checked), window, cx);
                    }))
                    .into_any_element()
            });
        let body = if let Some(value) = value {
            render_numeric_slider(editor, pointer, value, (0., 100., 1.), "%", window, cx)
        } else {
            generic_fields::render_generic_row(
                editor,
                "brightness",
                brightness,
                "/brightness",
                window,
                cx,
            )
        };
        left.push(
            theme::driver_panel("亮度", enabled, None, None, body, window, cx).into_any_element(),
        );
    }

    if let Some(off) = profile
        .get("switchOffLighting")
        .filter(|value| schema::has_content(value))
    {
        let mut body = div().flex().flex_col().gap_3();
        for (key, label) in [
            ("isDisplayOn", "当显示器关闭时"),
            ("isIdleEnabled", "当闲置超过以下时长（分钟）时"),
        ] {
            if let Some(checked) = off.get(key).and_then(Value::as_bool) {
                let pointer = format!("/switchOffLighting/{key}");
                body = body.child(
                    Checkbox::new(format!("light-off-{key}"))
                        .checked(checked)
                        .label(label)
                        .on_click(cx.listener(move |this, checked: &bool, window, cx| {
                            this.apply(&pointer, json!(*checked), window, cx);
                        })),
                );
            }
        }
        if let Some(value) = off.get("idleMinutes").and_then(Value::as_f64) {
            body = body.child(render_numeric_slider(
                editor,
                "/switchOffLighting/idleMinutes",
                value,
                (1., 15., 1.),
                " 分钟",
                window,
                cx,
            ));
        }
        left.push(
            theme::driver_panel(
                "关闭灯光",
                None,
                None,
                None,
                body.into_any_element(),
                window,
                cx,
            )
            .into_any_element(),
        );
    }

    if let Some(effects) = profile
        .get("quickEffects")
        .filter(|value| schema::has_content(value))
    {
        let advanced = editor.lighting_advanced;
        let tabs = theme::pill_track()
            .child(
                theme::pill_item("quick-effects", "快速效果", !advanced).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.commit_inline_edit(window, cx);
                        this.lighting_advanced = false;
                        cx.notify();
                    },
                )),
            )
            .child(
                theme::pill_item("advanced-effects", "高级效果", advanced).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.commit_inline_edit(window, cx);
                        this.lighting_advanced = true;
                        cx.notify();
                    },
                )),
            );
        let mut body = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(div().flex().child(tabs));
        if advanced {
            body = body.child(
                "高级效果由 Razer Chroma Studio 创建并管理。当前导出文件仅提供快速效果数据。",
            );
        } else {
            body = body.child("快速效果可以保存到设备配置文件中。");
            if let Some(id) = effects.get("selectedEffectId") {
                let mut presets = vec![effects.clone()];
                if let Some(document) = &editor.document {
                    for saved in document
                        .current
                        .profiles
                        .iter()
                        .filter_map(|profile| profile.data.get("quickEffects"))
                    {
                        if saved.get("selectedEffectId").is_some()
                            && !presets.iter().any(|preset| {
                                preset.get("selectedEffectId") == saved.get("selectedEffectId")
                            })
                        {
                            presets.push(saved.clone());
                        }
                    }
                }
                let view = cx.entity();
                let current_id = id.clone();
                let current_effects = effects.clone();
                let dropdown = Button::new("lighting-effect-select")
                    .label(format!("效果 {id} ▾"))
                    .small()
                    .outline()
                    .dropdown_menu(move |mut menu, _, _| {
                        for preset in &presets {
                            let id = preset["selectedEffectId"].clone();
                            let view = view.clone();
                            let mut next = current_effects.clone();
                            next["selectedEffectId"] = id.clone();
                            if let Some(fields) = next.as_object_mut() {
                                fields.remove("selectedEffectSetting");
                                if let Some(settings) = preset.get("selectedEffectSetting") {
                                    fields.insert("selectedEffectSetting".into(), settings.clone());
                                }
                            }
                            menu = menu.item(
                                PopupMenuItem::new(format!("效果 {id}"))
                                    .checked(current_id == id)
                                    .on_click(move |_, window, cx| {
                                        view.update(cx, |this, cx| {
                                            this.apply("/quickEffects", next.clone(), window, cx)
                                        });
                                    }),
                            );
                        }
                        menu
                    });
                body = body.child(dropdown).child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child("列表使用本文件已保存的效果预设，编号沿用原始配置。"),
                );
            }
        }
        if !advanced
            && let Some(color) = effects
                .pointer("/selectedEffectSetting/color1")
                .and_then(Value::as_str)
        {
            let control = if let Some(state) = &editor.color_picker {
                ColorPicker::new(state).small().into_any_element()
            } else {
                editor.render_inline_or_value(
                    "/quickEffects/selectedEffectSetting/color1",
                    color.to_owned(),
                    color.to_owned(),
                    px(100.),
                    window,
                    cx,
                )
            };
            body = body.child(theme::inspector_row(
                "颜色",
                "快速灯效主色",
                None,
                false,
                control,
            ));
        }
        let effects = effects.clone();
        body = body.child(
            Button::new("lighting-effect-parameters")
                .label("编辑效果参数")
                .small()
                .ghost()
                .on_click(cx.listener(move |this, _, window, cx| {
                    drawers::open_json_editor_sheet(
                        this,
                        "快速效果".into(),
                        "/quickEffects".into(),
                        &effects,
                        window,
                        cx,
                    );
                })),
        );
        right.push(
            theme::driver_panel(
                "效果",
                None,
                None,
                None,
                body.into_any_element(),
                window,
                cx,
            )
            .into_any_element(),
        );
    }

    for (key, title, description, range, unit, is_left) in [
        (
            "powerSavingValue",
            "无线节能",
            "在闲置以下时间（分钟）后进入睡眠模式。",
            (1., 15., 1.),
            " 分钟",
            true,
        ),
        (
            "lowPowerMode",
            "低能耗模式",
            "处于无线模式时，当电池电量低于以下百分比时进入低能耗模式。",
            (5., 100., 1.),
            "%",
            false,
        ),
    ] {
        if let Some(value) = profile.get(key).filter(|value| schema::has_content(value)) {
            let pointer = format!("/{key}");
            let body = if let Some(value) = value.as_f64() {
                render_numeric_slider(editor, &pointer, value, range, unit, window, cx)
            } else {
                generic_fields::render_generic_row(editor, key, value, &pointer, window, cx)
            };
            let mut contents = div().flex().flex_col().gap_3().child(body);
            if key == "lowPowerMode" {
                contents = contents.child("当轮询率为 2000 Hz 及以上时，不支持低能耗模式。");
            }
            let card = theme::driver_panel(
                title,
                None,
                None,
                Some(description.into()),
                contents.into_any_element(),
                window,
                cx,
            )
            .into_any_element();
            if is_left {
                left.push(card);
            } else {
                right.push(card);
            }
        }
    }

    theme::settings_columns(left, right, window).into_any_element()
}

/// 数值滑杆在拖动时显示预览，松开后写回配置并形成一条撤销记录。
pub fn render_numeric_slider(
    editor: &mut Editor,
    pointer: &str,
    value: f64,
    range: (f32, f32, f32),
    unit: &str,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let state = editor.numeric_slider(pointer, value, range, false, window, cx);
    let current = state.read(cx).value().start();
    div()
        .flex()
        .flex_col()
        .flex_none()
        .min_w_0()
        .w_full()
        .gap_3()
        .child(
            div()
                .text_color(rgb(theme::RAZER_GREEN))
                .child(format!("{current:.0}{unit}")),
        )
        .child(Slider::new(&state))
        .child(
            div()
                .flex()
                .justify_between()
                .text_color(rgb(theme::TEXT_SECONDARY))
                .child(format!("{}{unit}", range.0))
                .child(format!("{}{unit}", range.1)),
        )
        .into_any_element()
}
