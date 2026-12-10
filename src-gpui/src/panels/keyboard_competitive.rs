use gpui::{
    AnyElement, Context, IntoElement, ParentElement as _, StatefulInteractiveElement as _,
    Styled as _, Window, div, px, rgb,
};
use gpui_component::{
    Disableable as _, IconName, Sizable as _,
    button::{Button, ButtonVariants as _},
    checkbox::Checkbox,
    menu::{DropdownMenu as _, PopupMenuItem},
    switch::Switch,
};
use serde_json::{Value, json};

use crate::{
    editor::Editor,
    panels::{drawers, generic_fields, keyboard_visual},
    schema, theme,
};

/// GPUI reports shifted punctuation as characters. Store the underlying driver's key ID.
pub fn recorded_key(key: &str) -> Option<String> {
    let aliases = [
        ("escape", "KEY_ESC"),
        ("`", "KEY_TILDE"),
        ("~", "KEY_TILDE"),
        ("!", "KEY_1"),
        ("@", "KEY_2"),
        ("#", "KEY_3"),
        ("$", "KEY_4"),
        ("%", "KEY_5"),
        ("^", "KEY_6"),
        ("&", "KEY_7"),
        ("*", "KEY_8"),
        ("(", "KEY_9"),
        (")", "KEY_0"),
        ("-", "KEY_HYPEN"),
        ("_", "KEY_HYPEN"),
        ("=", "KEY_EQUAL"),
        ("+", "KEY_EQUAL"),
        ("[", "KEY_OPEN_SQUARE_BRACKET"),
        ("{", "KEY_OPEN_SQUARE_BRACKET"),
        ("]", "KEY_CLOSE_SQUARE_BRACKET"),
        ("}", "KEY_CLOSE_SQUARE_BRACKET"),
        ("\\", "KEY_BACKSLASH"),
        ("|", "KEY_BACKSLASH"),
        (";", "KEY_SEMICOLON"),
        (":", "KEY_SEMICOLON"),
        ("'", "KEY_APOSTROPHE"),
        ("\"", "KEY_APOSTROPHE"),
        (",", "KEY_COMMA"),
        ("<", "KEY_COMMA"),
        (".", "KEY_PERIOD"),
        (">", "KEY_PERIOD"),
        ("/", "KEY_SLASH"),
        ("?", "KEY_SLASH"),
        ("space", "KEY_SPACEBAR"),
        ("enter", "KEY_ENTER"),
        ("tab", "KEY_TAB"),
        ("backspace", "KEY_BACKSPACE"),
        ("capslock", "KEY_CAPS_LOCK"),
        ("insert", "KEY_INSERT"),
        ("delete", "KEY_DELETE"),
        ("home", "KEY_HOME"),
        ("end", "KEY_END"),
        ("pageup", "KEY_PAGE_UP"),
        ("pagedown", "KEY_PAGE_DOWN"),
        ("up", "KEY_UP_ARROW"),
        ("down", "KEY_DOWN_ARROW"),
        ("left", "KEY_LEFT_ARROW"),
        ("right", "KEY_RIGHT_ARROW"),
        ("printscreen", "KEY_PRINT_SCREEN"),
        ("scrolllock", "KEY_SCROLL_LOCK"),
        ("pause", "KEY_PAUSE"),
        ("menu", "KEY_APPLICATION"),
    ];
    if let Some((_, id)) = aliases.iter().find(|(name, _)| *name == key) {
        return Some((*id).to_owned());
    }
    if key.len() == 1 && key.as_bytes()[0].is_ascii_alphanumeric() {
        return Some(format!("KEY_{}", key.to_ascii_uppercase()));
    }
    if let Some(number) = key
        .strip_prefix('f')
        .and_then(|number| number.parse::<u8>().ok())
        && (1..=24).contains(&number)
    {
        return Some(format!("KEY_F{number}"));
    }
    None
}

pub const SPECIAL_KEYS: [&str; 7] = [
    "KEY_LEFT_SHIFT",
    "KEY_RIGHT_SHIFT",
    "KEY_LEFT_CTRL",
    "KEY_RIGHT_CTRL",
    "KEY_LEFT_ALT",
    "KEY_RIGHT_ALT",
    "KEY_CAPS_LOCK",
];

pub fn special_key_states() -> [bool; 7] {
    #[cfg(target_os = "windows")]
    {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn GetKeyState(virtual_key: i32) -> i16;
        }
        // GPUI sends these keys as ModifiersChanged, including Caps Lock.
        let virtual_keys = [0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0x14];
        virtual_keys.map(|virtual_key| unsafe { GetKeyState(virtual_key) < 0 })
    }
    #[cfg(not(target_os = "windows"))]
    {
        [false; 7]
    }
}

pub fn snap_tap_contains(profile: Option<&Value>, key: &str) -> bool {
    profile
        .and_then(|profile| profile.pointer("/snapTap/keyList"))
        .and_then(Value::as_array)
        .is_some_and(|pairs| {
            pairs.iter().any(|pair| {
                ["key1", "key2"].iter().any(|field| {
                    pair.get(*field)
                        .and_then(Value::as_str)
                        .is_some_and(|saved| keyboard_visual::canonical_key(saved) == key)
                })
            })
        })
}

pub fn replace_recorded_key(
    profile: Option<&Value>,
    path: &str,
    key: &str,
) -> Result<(String, Value), String> {
    let profile = profile.ok_or("请先打开配置文件")?;
    let old = profile
        .pointer(path)
        .and_then(Value::as_str)
        .ok_or("此键位已变化，请重新选择")?;
    if keyboard_visual::canonical_key(old) == key {
        return Ok((path.into(), json!(old)));
    }
    if path.starts_with("/snapTap/keyList/") && snap_tap_contains(Some(profile), key) {
        return Err("此键已用于 SNAP TAP 键对，请选择其他键".into());
    }
    if let Some((parent, _)) = path.rsplit_once('/')
        && let Some(keys) = profile.pointer(parent).and_then(Value::as_array)
        && keys
            .iter()
            .filter_map(Value::as_str)
            .any(|saved| keyboard_visual::canonical_key(saved) == key)
    {
        return Err("此键已在键组中，请选择其他键".into());
    }
    Ok((path.into(), json!(key)))
}

pub fn append_recorded_key(
    profile: Option<&Value>,
    path: &str,
    key: &str,
) -> Result<(String, Value), String> {
    let mut keys = profile
        .and_then(|profile| profile.pointer(path))
        .and_then(Value::as_array)
        .cloned()
        .ok_or("键组已变化，请重新选择")?;
    if keys.iter().any(|value| !value.is_string()) {
        return Err("当前键组包含扩展结构，请通过原始配置编辑".into());
    }
    if keys
        .iter()
        .filter_map(Value::as_str)
        .any(|saved| keyboard_visual::canonical_key(saved) == key)
    {
        return Err("此键已在键组中，请选择其他键".into());
    }
    keys.push(json!(key));
    Ok((path.into(), Value::Array(keys)))
}

pub fn append_snap_tap_pair(
    profile: Option<&Value>,
    first: &str,
    second: &str,
) -> Result<(String, Value), String> {
    let mut pairs = profile
        .and_then(|profile| profile.pointer("/snapTap/keyList"))
        .and_then(Value::as_array)
        .cloned()
        .ok_or("键对已变化，请重新选择")?;
    if pairs.len() >= 4 {
        return Err("SNAP TAP 最多配置四对按键".into());
    }
    if first == second || snap_tap_contains(profile, first) || snap_tap_contains(profile, second) {
        return Err("键对需要两个独立且未用于其他键对的按键".into());
    }
    let id = pairs
        .iter()
        .filter_map(|pair| pair.get("id").and_then(Value::as_u64))
        .max()
        .unwrap_or(0)
        .checked_add(1)
        .ok_or("键对编号超出范围")?;
    pairs.push(json!({"id": id, "key1": first, "key2": second, "mode": "LAST_INPUT"}));
    Ok(("/snapTap/keyList".into(), Value::Array(pairs)))
}

fn render_key_list(
    editor: &mut Editor,
    keys: &[Value],
    path: &str,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let mut body = div().flex().flex_col().gap_2().min_w_0();
    let mut row = div().flex().flex_wrap().items_center().gap_2().min_w_0();
    for (index, value) in keys.iter().enumerate() {
        if let Some(key) = value.as_str() {
            let list_path = path.to_owned();
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(editor.render_key_recorder(&format!("{path}/{index}"), Some(key), cx))
                    .child(
                        Button::new(format!("remove-key-{path}-{index}"))
                            .icon(IconName::Delete)
                            .xsmall()
                            .ghost()
                            .tooltip("移除此键")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if let Some(mut next) = this
                                    .profile()
                                    .and_then(|profile| profile.pointer(&list_path))
                                    .and_then(Value::as_array)
                                    .cloned()
                                    && index < next.len()
                                {
                                    next.remove(index);
                                    this.apply(&list_path, Value::Array(next), window, cx);
                                }
                            })),
                    ),
            );
        } else {
            body = body.child(generic_fields::render_generic_row(
                editor,
                &index.to_string(),
                value,
                &format!("{path}/{index}"),
                window,
                cx,
            ));
        }
    }
    row = row.child(editor.render_key_recorder(path, None, cx));
    body.child(row).into_any_element()
}

/// 自定义页主设置中的游戏模式卡片。
pub fn render_gaming_mode(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> Vec<AnyElement> {
    let mut cards = Vec::new();

    if let Some(gm) = profile
        .get("gamingMode")
        .filter(|value| schema::has_content(value))
    {
        if gm.is_object() || gm.is_array() {
            let state = gm.get("state").and_then(Value::as_u64);
            let mut body = div().flex().flex_col().gap_2();
            if let Some(enabled) = gm.get("enableInGame").and_then(Value::as_bool) {
                body = body.child(
                    Checkbox::new("gm-only-in-game")
                        .label("仅在游戏中应用")
                        .checked(enabled)
                        .on_click(cx.listener(|this, checked: &bool, window, cx| {
                            this.apply("/gamingMode/enableInGame", json!(*checked), window, cx);
                        })),
                );
            }

            let disabled_keys = [
                (Some("isWindowsKeyDisabled"), "禁用 Windows 键"),
                (None, "禁用菜单键"),
                (Some("isAltTabDisabled"), "禁用 Alt + Tab"),
                (Some("isAltF4Disabled"), "禁用 Alt + F4"),
                (None, "禁用 Alt + Space"),
            ];
            let has_shortcut_rules = disabled_keys.iter().any(|(key, _)| {
                key.and_then(|key| gm.get(key))
                    .and_then(Value::as_bool)
                    .is_some()
            });
            if has_shortcut_rules {
                body = body.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child("当游戏模式启用时："),
                );
            }
            for (index, (key, label)) in disabled_keys.iter().enumerate() {
                if let Some(key) = key
                    && let Some(checked) = gm.get(*key).and_then(Value::as_bool)
                {
                    let pointer = format!("/gamingMode/{key}");
                    body = body.child(
                        Checkbox::new(format!("gm-rule-{index}"))
                            .checked(checked)
                            .label(*label)
                            .on_click(cx.listener(move |this, checked: &bool, window, cx| {
                                this.apply(&pointer, json!(*checked), window, cx);
                            })),
                    );
                } else {
                    body = body.child(
                        Checkbox::new(format!("gm-rule-{index}"))
                            .label(*label)
                            .disabled(true)
                            .tooltip("当前导出文件未提供此选项的独立字段。"),
                    );
                }
            }

            if let Some(custom) = gm
                .get("customGameMode")
                .filter(|value| schema::has_content(value))
            {
                let combos = custom.get("combos").and_then(Value::as_array);
                let mut combo_rows = Vec::new();
                if let Some(combos) = combos {
                    for (idx, combo) in combos.iter().enumerate() {
                        if !schema::has_content(combo) {
                            continue;
                        }
                        let mut row = div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .w_full()
                            .flex_none()
                            .min_w_0();
                        if let Some(enabled) = combo.get("enabled").and_then(Value::as_bool) {
                            let pointer =
                                format!("/gamingMode/customGameMode/combos/{idx}/enabled");
                            row = row.child(
                                Checkbox::new(format!("gm-combo-{idx}"))
                                    .checked(enabled)
                                    .label(format!("组合 {}", idx + 1))
                                    .on_click(cx.listener(
                                        move |this, checked: &bool, window, cx| {
                                            this.apply(&pointer, json!(*checked), window, cx);
                                        },
                                    )),
                            );
                        }
                        let mut keys = div().flex().flex_wrap().items_center().gap_2().min_w_0();
                        for key in ["key1", "key2"] {
                            if let Some(value) = combo.get(key).and_then(Value::as_str) {
                                let pointer =
                                    format!("/gamingMode/customGameMode/combos/{idx}/{key}");
                                keys = keys.child(editor.render_inline_or_value(
                                    &pointer,
                                    schema::clean_key_name(value),
                                    value.to_owned(),
                                    px(56.),
                                    window,
                                    cx,
                                ));
                            }
                        }
                        row = row.child(keys);
                        combo_rows.push(row.into_any_element());
                    }
                }

                if !combo_rows.is_empty() {
                    body = body.child(
                        div()
                            .mt_2()
                            .pt_2()
                            .border_t_1()
                            .border_color(rgb(theme::BORDER_SUBTLE))
                            .text_size(px(11.))
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("在游戏模式开启时禁用自定义快捷键："),
                    );
                    body = body.children(combo_rows);
                }
            }

            let state_switch = state.map(|state| {
                Switch::new("gm-state")
                    .checked(state == 1)
                    .small()
                    .on_click(cx.listener(|this, checked: &bool, window, cx| {
                        this.apply(
                            "/gamingMode/state",
                            json!(if *checked { 1 } else { 0 }),
                            window,
                            cx,
                        );
                    }))
                    .into_any_element()
            });
            cards.push(
                theme::driver_panel(
                    "游戏模式",
                    state_switch,
                    Some(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(theme::keycap_badge("FN", false))
                            .child("+")
                            .child(theme::keycap_badge("F10", false))
                            .into_any_element(),
                    ),
                    None,
                    body.into_any_element(),
                    window,
                    cx,
                )
                .into_any_element(),
            );
        } else {
            cards.push(
                theme::driver_panel(
                    "游戏模式",
                    None,
                    None,
                    None,
                    generic_fields::render_generic_row(
                        editor,
                        "gamingMode",
                        gm,
                        "/gamingMode",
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

/// 低频手柄输入、映射与测试说明共用一个默认收起的区域。
pub fn render_gamepad_custom(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let mut gamepad_rows = Vec::new();
    for (key, label, description, id) in [
        (
            "isEnableKeyboardKeys",
            "键盘输入直通",
            "即使按键已映射到摇杆控制操作，也允许键盘输入。",
            "kb-passthrough",
        ),
        (
            "isGamepadOverride",
            "游戏手柄覆盖",
            "禁用已分配给游戏手柄功能的按键录入键盘输入。",
            "kb-gamepad-override",
        ),
    ] {
        if let Some(value) = profile.get(key).filter(|value| schema::has_content(value)) {
            if let Some(enabled) = value.as_bool() {
                let pointer = format!("/{key}");
                let click_pointer = pointer.clone();
                gamepad_rows.push(
                    theme::inspector_row(
                        label,
                        description,
                        Some(pointer.clone().into()),
                        editor.highlight_path.as_deref() == Some(pointer.as_str()),
                        Switch::new(id)
                            .checked(enabled)
                            .small()
                            .on_click(cx.listener(move |this, checked: &bool, window, cx| {
                                this.apply(&click_pointer, json!(*checked), window, cx);
                            }))
                            .into_any_element(),
                    )
                    .into_any_element(),
                );
            } else {
                gamepad_rows.push(generic_fields::render_generic_row(
                    editor,
                    key,
                    value,
                    &format!("/{key}"),
                    window,
                    cx,
                ));
            }
        }
    }
    let expanded = editor.kb_gamepad_expanded;
    let toggle = Button::new("kb-gamepad-disclosure")
        .label(if expanded { "收起" } else { "展开" })
        .xsmall()
        .ghost()
        .on_click(cx.listener(|this, _, _, cx| {
            this.kb_gamepad_expanded = !this.kb_gamepad_expanded;
            cx.notify();
        }));
    let body = if expanded {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .children(gamepad_rows)
            .child(render_gamepad_settings(editor, profile, window, cx))
            .into_any_element()
    } else {
        div()
            .text_size(px(11.))
            .text_color(rgb(theme::TEXT_MUTED))
            .child("键盘输入直通 · 手柄映射覆盖 · 游戏手柄设置")
            .into_any_element()
    };
    theme::driver_panel(
        "游戏手柄输入自定义",
        Some(toggle.into_any_element()),
        None,
        None,
        body,
        window,
        cx,
    )
    .into_any_element()
}

/// 触发页中的 SNAP TAP、SNAP FLEX 与双键敲击优先卡片。
pub fn render_competitive_cards(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> Vec<AnyElement> {
    let mut cards = Vec::new();

    if let Some(st) = profile
        .get("snapTap")
        .filter(|value| schema::has_content(value))
    {
        if st.is_object() || st.is_array() {
            let enabled = st.get("isEnabled").and_then(Value::as_bool);
            let pairs = st.get("keyList").and_then(Value::as_array);
            let mut list = div().flex().flex_col().gap_2();
            if let Some(pairs) = pairs {
                for (idx, pair) in pairs.iter().enumerate() {
                    if !schema::has_content(pair) {
                        continue;
                    }
                    let key1 = pair
                        .get("key1")
                        .and_then(Value::as_str)
                        .filter(|s| !s.trim().is_empty());
                    let key2 = pair
                        .get("key2")
                        .and_then(Value::as_str)
                        .filter(|s| !s.trim().is_empty());
                    let mode = pair
                        .get("mode")
                        .and_then(Value::as_str)
                        .filter(|s| !s.trim().is_empty());
                    let mut handled = vec!["id"];
                    let mut pair_content =
                        div().flex().flex_wrap().min_w_0().items_center().gap_2();
                    for (key, value) in [("key1", key1), ("key2", key2)] {
                        if let Some(value) = value {
                            let pointer = format!("/snapTap/keyList/{idx}/{key}");
                            handled.push(key);
                            pair_content = pair_content.child(editor.render_key_recorder(
                                &pointer,
                                Some(value),
                                cx,
                            ));
                        }
                    }
                    if let Some(mode) = mode {
                        handled.push("mode");
                        let mode_pointer = format!("/snapTap/keyList/{idx}/mode");
                        let view = cx.entity();
                        let current_mode = mode.to_owned();
                        let mode_label = Button::new(format!("st-mode-{idx}"))
                            .label(format!("{} ▾", schema::snap_tap_mode_label(mode)))
                            .small()
                            .outline()
                            .dropdown_menu(move |mut menu, _, _| {
                                for option in ["LAST_INPUT", "FIRST_INPUT", "NEUTRAL"] {
                                    let view = view.clone();
                                    let pointer = mode_pointer.clone();
                                    menu = menu.item(
                                        PopupMenuItem::new(
                                            schema::snap_tap_mode_label(option).to_owned(),
                                        )
                                        .checked(current_mode == option)
                                        .on_click(
                                            move |_, window, cx| {
                                                view.update(cx, |this, cx| {
                                                    this.apply(&pointer, json!(option), window, cx)
                                                });
                                            },
                                        ),
                                    );
                                }
                                menu
                            });
                        pair_content = pair_content.child(mode_label);
                    }
                    let extras = generic_fields::render_unmapped_children(
                        editor,
                        pair,
                        &format!("/snapTap/keyList/{idx}"),
                        &handled,
                        window,
                        cx,
                    );
                    if !handled.is_empty() {
                        list = list.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .px_3()
                                .py_2()
                                .rounded(px(5.))
                                .border_1()
                                .border_color(rgb(theme::BORDER_SUBTLE))
                                .bg(rgb(theme::BG_CONTROL))
                                .child(pair_content)
                                .child(
                                    Button::new(format!("st-del-{idx}"))
                                        .icon(IconName::Delete)
                                        .xsmall()
                                        .ghost()
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            if let Some(mut next) = this
                                                .profile()
                                                .and_then(|profile| {
                                                    profile.pointer("/snapTap/keyList")
                                                })
                                                .and_then(Value::as_array)
                                                .cloned()
                                            {
                                                if idx < next.len() {
                                                    next.remove(idx);
                                                    this.apply(
                                                        "/snapTap/keyList",
                                                        Value::Array(next),
                                                        window,
                                                        cx,
                                                    );
                                                }
                                            }
                                        })),
                                ),
                        );
                    }
                    list = list.children(extras);
                }
                if pairs.len() < 4 {
                    list = list.child(editor.render_snap_tap_add(cx));
                }
            }
            let mut body = div().flex().flex_col().gap_2();
            if pairs.is_some() {
                body = body.child(list);
            }
            let mut handled = vec!["pressedKeys"];
            if enabled.is_some() {
                handled.push("isEnabled");
            }
            if pairs.is_some() {
                handled.push("keyList");
            }
            body = body.children(generic_fields::render_unmapped_children(
                editor, st, "/snapTap", &handled, window, cx,
            ));
            cards.push(
            theme::driver_panel(
                "SNAP TAP",
                enabled.map(|enabled|
                    Switch::new("st-enable")
                        .checked(enabled)
                        .small()
                        .on_click(cx.listener(|this, checked: &bool, window, cx| {
                            this.apply("/snapTap/isEnabled", json!(*checked), window, cx);
                        }))
                        .into_any_element()),
                Some(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(theme::keycap_badge("FN", false))
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(theme::TEXT_MUTED))
                                .child("+"),
                        )
                        .child(theme::keycap_badge("L SHIFT", false))
                        .into_any_element(),
                ),
                Some(
                    "该功能可防止所选按键同时触发，\n并且后面按下的按键会覆盖前面按下的按键。\n最多可自定义四对独特的按键。"
                        .into(),
                ),
                body.into_any_element(), window, cx
            )
            .into_any_element(),
        );
        } else {
            cards.push(
                theme::driver_panel(
                    "SNAP TAP",
                    None,
                    None,
                    None,
                    generic_fields::render_generic_row(
                        editor, "snapTap", st, "/snapTap", window, cx,
                    ),
                    window,
                    cx,
                )
                .into_any_element(),
            );
        }
    }

    if let Some(sf) = profile
        .get("singleKeySnapTap")
        .filter(|value| schema::has_content(value))
    {
        if sf.is_object() || sf.is_array() {
            let enabled = sf.get("isEnabled").and_then(Value::as_bool);
            let key_list = sf.get("keyList").and_then(Value::as_array);
            let configured = key_list
                .map(|items| {
                    items
                        .iter()
                        .filter(|item| schema::has_content(item))
                        .count()
                })
                .unwrap_or(0);
            let mut body = div().flex().flex_col().gap_2();
            if key_list.is_some() {
                let sf_clone = sf.clone();
                body = body.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .font_family("Cascadia Mono")
                                .text_size(px(11.5))
                                .text_color(rgb(theme::TEXT_SECONDARY))
                                .child(if configured == 0 {
                                    "尚未配置按键".to_string()
                                } else {
                                    format!("已配置 {configured} 个按键")
                                }),
                        )
                        .child(
                            Button::new("sf-json-edit")
                                .label("编辑键位列表")
                                .xsmall()
                                .outline()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    drawers::open_json_editor_sheet(
                                        this,
                                        "SNAP FLEX".into(),
                                        "/singleKeySnapTap".into(),
                                        &sf_clone,
                                        window,
                                        cx,
                                    );
                                })),
                        ),
                );
            }
            let mut handled = Vec::new();
            if enabled.is_some() {
                handled.push("isEnabled");
            }
            if key_list.is_some() {
                handled.push("keyList");
            }
            body = body.children(generic_fields::render_unmapped_children(
                editor,
                sf,
                "/singleKeySnapTap",
                &handled,
                window,
                cx,
            ));
            cards.push(theme::driver_panel(
                    "SNAP FLEX",
                    enabled.map(|enabled| {
                        Switch::new("sf-enable")
                            .checked(enabled)
                            .small()
                            .on_click(cx.listener(|this, checked: &bool, window, cx| {
                                this.apply("/singleKeySnapTap/isEnabled", json!(*checked), window, cx);
                            }))
                            .into_any_element()
                    }),
                    None,
                    Some(
                        "最多可指定四个按键在松开时执行特定操作。\n每个按键都会在断点（即按键松开时）\n激活其输出。"
                            .into(),
                    ),
                    body.into_any_element(),
                    window,
                    cx,
                )
                .into_any_element(),
            );
        } else {
            cards.push(
                theme::driver_panel(
                    "SNAP FLEX",
                    None,
                    None,
                    None,
                    generic_fields::render_generic_row(
                        editor,
                        "singleKeySnapTap",
                        sf,
                        "/singleKeySnapTap",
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

    if let Some(dk) = profile
        .get("dualKeypressPriority")
        .filter(|value| schema::has_content(value))
    {
        if dk.is_object() || dk.is_array() {
            let enabled = dk.get("isEnabled").and_then(Value::as_bool);
            let keys = dk.get("keys").and_then(Value::as_array);
            let mut body = div().flex().flex_col().gap_2();
            if let Some(keys) = keys {
                if keys.iter().all(Value::is_string) {
                    body = body.child(render_key_list(
                        editor,
                        keys,
                        "/dualKeypressPriority/keys",
                        window,
                        cx,
                    ));
                } else {
                    let dk_clone = dk.clone();
                    body = body.child(
                        Button::new("dk-json-edit")
                            .label("配置键组")
                            .xsmall()
                            .outline()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                drawers::open_json_editor_sheet(
                                    this,
                                    "双键敲击优先".into(),
                                    "/dualKeypressPriority".into(),
                                    &dk_clone,
                                    window,
                                    cx,
                                );
                            })),
                    );
                }
            }
            let mut handled = Vec::new();
            if enabled.is_some() {
                handled.push("isEnabled");
            }
            if keys.is_some() {
                handled.push("keys");
            }
            body = body.children(generic_fields::render_unmapped_children(
                editor,
                dk,
                "/dualKeypressPriority",
                &handled,
                window,
                cx,
            ));
            cards.push(
                theme::driver_panel(
                    "双键敲击优先",
                    enabled.map(|enabled| {
                        Switch::new("dk-enable")
                            .checked(enabled)
                            .small()
                            .on_click(cx.listener(|this, checked: &bool, window, cx| {
                                this.apply(
                                    "/dualKeypressPriority/isEnabled",
                                    json!(*checked),
                                    window,
                                    cx,
                                );
                            }))
                            .into_any_element()
                    }),
                    None,
                    Some(
                        "将一对选定的移动按键设置为保持激活状态，\n只有在释放最初按下的其中一个按键时，\n才更新激活键对。"
                            .into(),
                    ),
                    body.into_any_element(),
                    window,
                    cx,
                )
                .into_any_element(),
            );
        } else {
            cards.push(
                theme::driver_panel(
                    "双键敲击优先",
                    None,
                    None,
                    None,
                    generic_fields::render_generic_row(
                        editor,
                        "dualKeypressPriority",
                        dk,
                        "/dualKeypressPriority",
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

fn render_gamepad_settings(
    _editor: &mut Editor,
    _profile: &Value,
    _window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let mut body = div().flex().flex_col().gap_4();
    for (id, label) in [
        ("stick", "将 W、A、S 和 D 绑定到左摇杆的移动操作"),
        ("shoulders", "将 Q 和 E 绑定到左右扳机键"),
    ] {
        body = body.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_3()
                .child(div().flex_1().min_w(px(180.)).child(label))
                .child(
                    Button::new(format!("gamepad-{id}"))
                        .label("配置映射")
                        .small()
                        .outline()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if let Some(mappings) = this
                                .profile()
                                .and_then(|profile| profile.get("mappings"))
                                .cloned()
                            {
                                drawers::open_json_editor_sheet(
                                    this,
                                    "游戏手柄映射".into(),
                                    "/mappings".into(),
                                    &mappings,
                                    window,
                                    cx,
                                );
                            }
                        })),
                ),
        );
    }
    body = body
        .child(
            div()
                .text_color(rgb(theme::TEXT_SECONDARY))
                .child("要继续使用其他按键，请确保已打开键盘输入直通功能。"),
        )
        .child(
            div()
                .pt_4()
                .border_t_1()
                .border_color(rgb(theme::BORDER_STRONG))
                .child("游戏手柄测试"),
        )
        .child(
            div()
                .text_color(rgb(theme::TEXT_MUTED))
                .child("实时摇杆与扳机输入由连接设备的驱动测试。此处编辑配置中的映射数据。"),
        );
    body.into_any_element()
}

pub fn render_interrupt_cards(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> Vec<AnyElement> {
    let mut cards = Vec::new();
    if let Some(ik) = profile
        .get("interruptKey")
        .filter(|value| schema::has_content(value))
    {
        if ik.is_object() || ik.is_array() {
            let enabled = ik.get("isEnabled").and_then(Value::as_bool);
            let trigger = ik
                .get("interruptionKey")
                .and_then(Value::as_str)
                .filter(|value| !value.trim().is_empty());
            let mut body = div().flex().flex_col().gap_1();
            let mut handled = Vec::new();
            if let Some(trigger) = trigger {
                handled.push("interruptionKey");
                let saved_interrupt = ik.clone();
                let mut choices = theme::pill_track()
                    .child(
                        theme::pill_item("interrupt-any", "任意", trigger == "any").on_click(
                            cx.listener(|this, _, window, cx| {
                                this.apply(
                                    "/interruptKey/interruptionKey",
                                    json!("any"),
                                    window,
                                    cx,
                                );
                            }),
                        ),
                    )
                    .child(
                        theme::pill_item("interrupt-specific", "特定", trigger != "any").on_click(
                            cx.listener(move |this, _, window, cx| {
                                drawers::open_json_editor_sheet(
                                    this,
                                    "特定中断键".into(),
                                    "/interruptKey".into(),
                                    &saved_interrupt,
                                    window,
                                    cx,
                                );
                            }),
                        ),
                    );
                if trigger != "any" {
                    choices =
                        choices.child(theme::keycap_badge(schema::clean_key_name(trigger), true));
                }
                body = body.child(div().flex().child(choices));
                if trigger == "any" {
                    body = body.child(
                        div()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("按任意键可中断宏或按键操作。"),
                    );
                }
            }
            if enabled.is_some() {
                handled.push("isEnabled");
            }
            body = body.children(generic_fields::render_unmapped_children(
                editor,
                ik,
                "/interruptKey",
                &handled,
                window,
                cx,
            ));
            cards.push(
                theme::driver_panel(
                    "宏和击键中断",
                    enabled.map(|enabled| {
                        Switch::new("ik-enable")
                            .checked(enabled)
                            .small()
                            .on_click(cx.listener(|this, checked: &bool, window, cx| {
                                this.apply("/interruptKey/isEnabled", json!(*checked), window, cx);
                            }))
                            .into_any_element()
                    }),
                    None,
                    Some("配置可中断当前持续按键输出的触发键。".into()),
                    body.into_any_element(),
                    window,
                    cx,
                )
                .into_any_element(),
            );
        } else {
            cards.push(
                theme::driver_panel(
                    "宏和击键中断",
                    None,
                    None,
                    None,
                    generic_fields::render_generic_row(
                        editor,
                        "interruptKey",
                        ik,
                        "/interruptKey",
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
