use serde_json::Value;
use synapse4_core::DecodedDocument;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceKind {
    Mouse,
    Keyboard,
    Audio,
    Controller,
    Generic,
}

impl DeviceKind {
    pub fn badge(self) -> &'static str {
        match self {
            Self::Mouse => "MOUSE",
            Self::Keyboard => "KEYBOARD",
            Self::Audio => "AUDIO",
            Self::Controller => "CONTROLLER",
            Self::Generic => "DEVICE",
        }
    }

    pub fn zh_label(self) -> &'static str {
        match self {
            Self::Mouse => "鼠标",
            Self::Keyboard => "键盘",
            Self::Audio => "音频设备",
            Self::Controller => "手柄/控制器",
            Self::Generic => "外设",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SectionId {
    MouseSensor,
    MouseCurve,
    MouseBindings,
    KeyboardCustom,
    KeyboardTrigger,
    Calibration,
    LightingPower,
    GenericCore,
    MetadataAndExtra,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeckSection {
    pub id: SectionId,
    pub number: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
}

pub fn detect_device_kind(category: &str, profile: &Value) -> DeviceKind {
    match category.trim().to_ascii_uppercase().as_str() {
        "MOUSE" | "MICE" => return DeviceKind::Mouse,
        "KEYBOARD" | "KEYBOARDS" => return DeviceKind::Keyboard,
        "HEADSET" | "AUDIO" | "SPEAKER" | "MICROPHONE" => return DeviceKind::Audio,
        "CONTROLLER" | "GAMEPAD" | "KEYPAD" => return DeviceKind::Controller,
        _ => {}
    }
    if has_any_key(profile, &["dpi", "dpiStages", "dynamicSensitivity"]) {
        DeviceKind::Mouse
    } else if has_any_key(
        profile,
        &["actuationPoint", "snapTap", "gamingMode", "bottomDeadzone"],
    ) || has_keyboard_key_mappings(profile)
    {
        DeviceKind::Keyboard
    } else {
        DeviceKind::Generic
    }
}

/// 常见 Razer USB PID 到产品名兜底映射（当导出文件 deviceName 为空时启用）。
pub fn lookup_razer_pid(product_id: u64) -> Option<&'static str> {
    match product_id {
        0x00C0 => Some("Razer Viper V3 Pro"),
        0x00C1 => Some("Razer Viper V3 Pro (Dongle)"),
        0x00B6 => Some("Razer DeathAdder V3 Pro"),
        0x00B7 => Some("Razer DeathAdder V3 Pro (Dongle)"),
        0x00B2 => Some("Razer DeathAdder V3"),
        0x00AA => Some("Razer Basilisk V3 Pro"),
        0x00A5 => Some("Razer Viper V2 Pro"),
        0x00A6 => Some("Razer Viper V2 Pro (Dongle)"),
        0x0099 => Some("Razer Basilisk V3"),
        0x00B8 => Some("Razer Viper V3 HyperSpeed"),
        0x02EA => Some("Razer Huntsman V3 HE Magnetic Tenkeyless 8KHz"),
        0x02A6 => Some("Razer Huntsman V3 Pro"),
        0x02A7 => Some("Razer Huntsman V3 Pro Tenkeyless"),
        0x02B0 => Some("Razer Huntsman V3 Pro Mini"),
        0x0287 => Some("Razer BlackWidow V4 Pro"),
        0x028D => Some("Razer BlackWidow V4 75%"),
        _ => None,
    }
}

pub fn resolve_device_name(document: &DecodedDocument, kind: DeviceKind) -> String {
    let trimmed = document.device_name.trim();
    if !trimmed.is_empty() {
        return trimmed.to_owned();
    }
    if let Some(known) = lookup_razer_pid(document.product_id) {
        return known.to_owned();
    }
    let label = kind.zh_label();
    let pid = document.product_id;
    format!("Razer {label} (PID 0x{pid:04X})")
}

pub fn has_any_key(profile: &Value, keys: &[&str]) -> bool {
    keys.iter()
        .any(|key| profile.get(*key).is_some_and(crate::schema::has_content))
}

pub fn has_mouse_curve(profile: &Value) -> bool {
    profile
        .get("dynamicSensitivity")
        .and_then(|v| v.get("points"))
        .and_then(Value::as_array)
        .is_some_and(|points| points.iter().any(crate::schema::has_content))
}

pub fn has_keyboard_key_mappings(profile: &Value) -> bool {
    profile
        .get("mappings")
        .and_then(Value::as_array)
        .is_some_and(|items| {
            items.iter().any(|item| {
                item.get("inputID")
                    .and_then(Value::as_str)
                    .is_some_and(|id| id.starts_with("KEY_"))
            })
        })
}

pub fn has_keyboard_analog_trigger(profile: &Value) -> bool {
    if has_any_key(profile, &["continuousRapidTrigger"]) {
        return true;
    }
    profile
        .get("mappings")
        .and_then(Value::as_array)
        .is_some_and(|items| {
            items.iter().any(|item| {
                item.get("mapping")
                    .and_then(Value::as_array)
                    .is_some_and(|arr| {
                        arr.iter().any(|m| {
                            m.get("rapidTrigger")
                                .is_some_and(crate::schema::has_content)
                                || m.get("actuationPoint")
                                    .is_some_and(crate::schema::has_content)
                        })
                    })
            })
        })
}

pub const MOUSE_SENSOR_KEYS: &[&str] = &[
    "dpi",
    "dpiStages",
    "pollingRate",
    "pollingRateWireless",
    "inGamePollingRate",
    "selectedSensitivityMatcher",
];

pub const MOUSE_BINDING_KEYS: &[&str] = &[
    "mappings",
    "sidePanelMappings",
    "macro",
    "indicatorLedStatus",
];

pub const KEYBOARD_CUSTOM_KEYS: &[&str] = &[
    "mappings",
    "gamingMode",
    "pollingRate",
    "bottomDeadzone",
    "isEnableKeyboardKeys",
    "isGamepadOverride",
    "interruptKey",
];

pub const KEYBOARD_COMPETITIVE_KEYS: &[&str] =
    &["snapTap", "singleKeySnapTap", "dualKeypressPriority"];

pub const LIGHTING_POWER_KEYS: &[&str] = &[
    "brightness",
    "quickEffects",
    "switchOffLighting",
    "lowPowerMode",
    "powerSavingValue",
    "indicatorLedStatus",
];

const NUMBERS: &[&str] = &["01", "02", "03", "04", "05", "06"];

fn has_mouse_bindings(profile: &Value) -> bool {
    MOUSE_BINDING_KEYS
        .iter()
        .any(|key| profile.get(*key).is_some_and(crate::schema::has_content))
}

fn has_generic_core(profile: &Value) -> bool {
    profile.as_object().is_some_and(|map| {
        map.keys().any(|key| {
            let k = key.as_str();
            !matches!(k, "name" | "guid")
                && !LIGHTING_POWER_KEYS.contains(&k)
                && map.get(key).is_some_and(crate::schema::has_content)
        })
    })
}

fn has_metadata_and_extra(kind: DeviceKind, profile: &Value) -> bool {
    ["name", "guid"]
        .iter()
        .any(|key| profile.get(*key).is_some_and(crate::schema::has_content))
        || !extra_top_keys(kind, profile).is_empty()
}

fn section_copy(kind: DeviceKind, id: SectionId) -> (&'static str, &'static str) {
    match id {
        SectionId::MouseSensor => ("性能", "灵敏度 · 轮询率 · 灵敏度匹配"),
        SectionId::MouseCurve => ("高级", "动态灵敏度 · 旋转"),
        SectionId::MouseBindings => ("自定义", "按键映射 · LED 指示灯"),
        SectionId::KeyboardCustom => ("自定义", "按键映射 · 游戏模式 · 轮询率 · 开关死区"),
        SectionId::KeyboardTrigger => {
            ("触发", "键位多选 · 逐键触发行程与灵敏度 · 全局连续快速触发")
        }
        SectionId::Calibration => ("校准", "配置内校准数据"),
        SectionId::GenericCore => ("设备参数", "按原始结构呈现并无损编辑全部设备配置"),
        SectionId::LightingPower => match kind {
            DeviceKind::Mouse => ("电源", "无线节能 · 低能耗模式"),
            DeviceKind::Keyboard => ("灯光", "亮度 · 关闭灯光 · 效果"),
            _ => ("灯光与电源", "背光 · 快速灯效 · 休眠与电量策略"),
        },
        SectionId::MetadataAndExtra => match kind {
            DeviceKind::Mouse => ("元数据与扩展", "配置名称 · GUID · 其他全部保留字段"),
            DeviceKind::Keyboard => ("元数据与扩展", "配置名称 · GUID · 已校准键与其余字段"),
            _ => ("元数据与扩展", "配置名称 · GUID · 其他未知字段"),
        },
    }
}

/// 鼠键菜单沿用驱动顺序，原始数据页通过工具栏访问。
pub fn build_sections(kind: DeviceKind, profile: &Value) -> Vec<DeckSection> {
    let mut ids = Vec::new();
    match kind {
        DeviceKind::Mouse => {
            if crate::schema::has_content(profile) {
                ids.extend([
                    SectionId::MouseBindings,
                    SectionId::MouseSensor,
                    SectionId::LightingPower,
                    SectionId::Calibration,
                    SectionId::MouseCurve,
                ]);
            }
            if crate::schema::has_content(profile) {
                ids.push(SectionId::MetadataAndExtra);
            }
        }
        DeviceKind::Keyboard => {
            if crate::schema::has_content(profile) {
                ids.extend([
                    SectionId::KeyboardCustom,
                    SectionId::KeyboardTrigger,
                    SectionId::LightingPower,
                ]);
            }
            if crate::schema::has_content(profile) {
                ids.push(SectionId::MetadataAndExtra);
            }
        }
        DeviceKind::Audio | DeviceKind::Controller | DeviceKind::Generic => {
            if has_generic_core(profile) {
                ids.push(SectionId::GenericCore);
            }
            if has_any_key(profile, LIGHTING_POWER_KEYS) {
                ids.push(SectionId::LightingPower);
            }
            if has_metadata_and_extra(kind, profile) {
                ids.push(SectionId::MetadataAndExtra);
            }
        }
    }

    ids.into_iter()
        .enumerate()
        .map(|(idx, id)| {
            let (title, subtitle) = section_copy(kind, id);
            DeckSection {
                id,
                number: NUMBERS.get(idx).copied().unwrap_or("99"),
                title,
                subtitle,
            }
        })
        .collect()
}

/// 返回顶层键归属的模块，供全局搜索切换分页使用。
pub fn section_for_top_key(kind: DeviceKind, top_key: &str, profile: &Value) -> SectionId {
    match kind {
        DeviceKind::Mouse => {
            if top_key == "rotation" || top_key == "dynamicSensitivity" && has_mouse_curve(profile)
            {
                SectionId::MouseCurve
            } else if MOUSE_SENSOR_KEYS.contains(&top_key) {
                SectionId::MouseSensor
            } else if MOUSE_BINDING_KEYS.contains(&top_key) {
                SectionId::MouseBindings
            } else if LIGHTING_POWER_KEYS.contains(&top_key) {
                SectionId::LightingPower
            } else {
                SectionId::MetadataAndExtra
            }
        }
        DeviceKind::Keyboard => {
            if top_key == "continuousRapidTrigger" {
                SectionId::KeyboardTrigger
            } else if KEYBOARD_COMPETITIVE_KEYS.contains(&top_key) {
                SectionId::KeyboardTrigger
            } else if top_key == "calibratedKeys" {
                SectionId::MetadataAndExtra
            } else if KEYBOARD_CUSTOM_KEYS.contains(&top_key)
                && (top_key != "mappings" || has_keyboard_key_mappings(profile))
            {
                SectionId::KeyboardCustom
            } else if LIGHTING_POWER_KEYS.contains(&top_key) {
                SectionId::LightingPower
            } else {
                SectionId::MetadataAndExtra
            }
        }
        DeviceKind::Audio | DeviceKind::Controller | DeviceKind::Generic => {
            if LIGHTING_POWER_KEYS.contains(&top_key) {
                SectionId::LightingPower
            } else if matches!(top_key, "name" | "guid") {
                SectionId::MetadataAndExtra
            } else {
                SectionId::GenericCore
            }
        }
    }
}

/// 根据 JSON 路径选择最适合展示和高亮字段的区块。
pub fn section_for_pointer(
    kind: DeviceKind,
    top_key: &str,
    pointer: &str,
    profile: &Value,
) -> SectionId {
    if kind == DeviceKind::Keyboard
        && top_key == "mappings"
        && has_keyboard_analog_trigger(profile)
        && (pointer.contains("/rapidTrigger") || pointer.contains("/actuationPoint"))
    {
        SectionId::KeyboardTrigger
    } else {
        section_for_top_key(kind, top_key, profile)
    }
}

/// 返回未在专属驱动面板中直接渲染的顶层键，统一交由 `generic_fields.rs` 无损展示。
pub fn extra_top_keys(kind: DeviceKind, profile: &Value) -> Vec<String> {
    let Some(map) = profile.as_object() else {
        return Vec::new();
    };
    map.keys()
        .filter(|key| {
            let k = key.as_str();
            if !profile.get(*key).is_some_and(crate::schema::has_content) {
                return false;
            }
            if matches!(k, "name" | "guid") || LIGHTING_POWER_KEYS.contains(&k) {
                return false;
            }
            match kind {
                DeviceKind::Mouse => {
                    !MOUSE_SENSOR_KEYS.contains(&k)
                        && k != "rotation"
                        && !(k == "dynamicSensitivity" && has_mouse_curve(profile))
                        && !(MOUSE_BINDING_KEYS.contains(&k) && has_mouse_bindings(profile))
                }
                DeviceKind::Keyboard => {
                    let in_custom = KEYBOARD_CUSTOM_KEYS.contains(&k)
                        && (k != "mappings" || has_keyboard_key_mappings(profile));
                    !in_custom
                        && !KEYBOARD_COMPETITIVE_KEYS.contains(&k)
                        && k != "continuousRapidTrigger"
                }
                DeviceKind::Audio | DeviceKind::Controller | DeviceKind::Generic => false,
            }
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::json;
    use synapse4_core::codec;

    use super::*;

    fn load_fixture(rel: &str) -> DecodedDocument {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let root = manifest_dir.join("..").join(rel);
        let raw = std::fs::read_to_string(&root).expect("fixture readable");
        codec::decode_synapse4_str(raw.trim_start_matches('\u{feff}')).expect("fixture valid")
    }

    #[test]
    fn mouse_fixture_resolves_pid_and_includes_curve_section() {
        let doc = load_fixture("fixtures/synapse4/mouse/v3p_1600×0.175.synapse4");
        let profile = &doc.profiles[0].data;
        let kind = detect_device_kind(&doc.category, profile);
        assert_eq!(kind, DeviceKind::Mouse);
        assert_eq!(resolve_device_name(&doc, kind), "Razer Viper V3 Pro");

        let sections = build_sections(kind, profile);
        assert!(sections.iter().any(|s| s.id == SectionId::MouseSensor));
        assert!(sections.iter().any(|s| s.id == SectionId::MouseCurve));
        assert!(sections.iter().any(|s| s.id == SectionId::LightingPower));
        assert!(sections.iter().any(|s| s.id == SectionId::MetadataAndExtra));
        assert!(sections.iter().any(|s| s.id == SectionId::MouseBindings));
        assert!(!sections.iter().any(|s| s.id == SectionId::KeyboardTrigger));

        assert_eq!(
            section_for_top_key(kind, "dynamicSensitivity", profile),
            SectionId::MouseCurve
        );
        assert_eq!(
            section_for_top_key(kind, "mappings", profile),
            SectionId::MouseBindings
        );
        let extra = extra_top_keys(kind, profile);
        assert!(!extra.iter().any(|k| k == "mappings"));
        assert!(!extra.iter().any(|k| k == "sidePanelMappings"));
    }

    #[test]
    fn keyboard_fixture_excludes_mouse_curve_and_detects_magnetic_sections() {
        let doc = load_fixture("fixtures/synapse4/keyboard/Huntsman V3 HE Magnetic 8KHz.synapse4");
        let profile = &doc.profiles[0].data;
        let kind = detect_device_kind(&doc.category, profile);
        assert_eq!(kind, DeviceKind::Keyboard);
        assert_eq!(
            resolve_device_name(&doc, kind),
            "Razer Huntsman V3 HE Magnetic Tenkeyless 8KHz"
        );
        assert!(has_keyboard_key_mappings(profile));
        assert!(has_keyboard_analog_trigger(profile));

        let sections = build_sections(kind, profile);
        assert!(!sections.iter().any(|s| s.id == SectionId::MouseCurve));
        assert!(!sections.iter().any(|s| s.id == SectionId::MouseSensor));
        assert!(!sections.iter().any(|s| s.id == SectionId::MouseBindings));
        assert!(sections.iter().any(|s| s.id == SectionId::KeyboardCustom));
        assert!(sections.iter().any(|s| s.id == SectionId::KeyboardTrigger));
        assert!(!sections.iter().any(|s| s.id == SectionId::Calibration));
        assert!(sections.iter().any(|s| s.id == SectionId::LightingPower));
        assert!(sections.iter().any(|s| s.id == SectionId::MetadataAndExtra));

        let extra = extra_top_keys(kind, profile);
        assert!(!extra.iter().any(|k| k == "calibratedKeys"));
        assert!(!extra.iter().any(|k| k == "macro"));
        assert!(!extra.iter().any(|k| k == "mappings"));
    }

    #[test]
    fn keyboard_menu_keeps_driver_order_when_analog_fields_are_absent() {
        let profile = json!({
            "name": "办公",
            "guid": "0000",
            "pollingRate": 1000,
            "gamingMode": { "state": 0 },
            "brightness": { "isEnabled": true, "value": 50 }
        });
        let kind = detect_device_kind("KEYBOARD", &profile);
        let sections = build_sections(kind, &profile);
        assert_eq!(
            sections.iter().map(|s| s.id).collect::<Vec<_>>(),
            vec![
                SectionId::KeyboardCustom,
                SectionId::KeyboardTrigger,
                SectionId::LightingPower,
                SectionId::MetadataAndExtra,
            ]
        );
        assert_eq!(
            sections.iter().map(|s| s.number).collect::<Vec<_>>(),
            vec!["01", "02", "03", "04"]
        );
        assert!(sections.iter().any(|s| s.id == SectionId::KeyboardTrigger));
        assert!(!sections.iter().any(|s| s.id == SectionId::MouseCurve));
    }

    #[test]
    fn generic_device_and_binding_routing_stay_consistent() {
        assert_eq!(lookup_razer_pid(0x00C0), Some("Razer Viper V3 Pro"));
        assert_eq!(
            lookup_razer_pid(0x02EA),
            Some("Razer Huntsman V3 HE Magnetic Tenkeyless 8KHz")
        );
        assert_eq!(lookup_razer_pid(0xFFFF), None);

        let unknown_doc = DecodedDocument {
            product_id: 0x0999,
            device_name: String::new(),
            category: "HEADSET".to_owned(),
            profiles: Vec::new(),
            macros: Value::Null,
            extra: serde_json::Map::new(),
        };
        let audio_name = resolve_device_name(&unknown_doc, DeviceKind::Audio);
        assert_eq!(audio_name, "Razer 音频设备 (PID 0x0999)");

        let audio_profile = json!({
            "name": "默认",
            "eq": [0, 1, 2],
            "brightness": { "isEnabled": true, "value": 80 }
        });
        let audio_kind = detect_device_kind("HEADSET", &audio_profile);
        assert_eq!(audio_kind, DeviceKind::Audio);
        let audio_sections = build_sections(audio_kind, &audio_profile);
        assert_eq!(
            audio_sections.iter().map(|s| s.id).collect::<Vec<_>>(),
            vec![
                SectionId::GenericCore,
                SectionId::LightingPower,
                SectionId::MetadataAndExtra,
            ]
        );
        assert_eq!(
            section_for_top_key(audio_kind, "eq", &audio_profile),
            SectionId::GenericCore
        );

        let mouse_with_bindings = json!({
            "dpi": { "x": 800, "y": 800 },
            "mappings": [{ "inputID": "BTN_4" }]
        });
        let sections = build_sections(DeviceKind::Mouse, &mouse_with_bindings);
        assert!(sections.iter().any(|s| s.id == SectionId::MouseBindings));
        assert_eq!(
            section_for_top_key(DeviceKind::Mouse, "mappings", &mouse_with_bindings),
            SectionId::MouseBindings
        );
        let mouse_extra = extra_top_keys(DeviceKind::Mouse, &mouse_with_bindings);
        assert!(!mouse_extra.iter().any(|k| k == "mappings"));
    }

    #[test]
    fn empty_sections_and_recursive_empty_extensions_are_hidden() {
        let profile = json!({
            "name": "  ",
            "guid": null,
            "dpi": {},
            "dpiStages": {"stages": []},
            "dynamicSensitivity": {"points": []},
            "mappings": [],
            "brightness": {"nested": {"value": null}},
            "unknownExtension": {"list": [], "value": ""}
        });

        assert!(build_sections(DeviceKind::Mouse, &profile).is_empty());
        assert!(extra_top_keys(DeviceKind::Mouse, &profile).is_empty());
    }

    #[test]
    fn false_and_zero_keep_their_sections_visible() {
        let profile = json!({
            "dpi": {"x": 0, "enabled": false},
            "rotation": {"isEnabled": false, "value": 0},
            "brightness": {"isEnabled": false, "value": 0}
        });

        let sections = build_sections(DeviceKind::Mouse, &profile);
        assert!(
            sections
                .iter()
                .any(|section| section.id == SectionId::MouseSensor)
        );
        assert!(
            sections
                .iter()
                .any(|section| section.id == SectionId::LightingPower)
        );
    }

    #[test]
    fn nested_keyboard_trigger_search_targets_the_trigger_section() {
        let profile = json!({
            "mappings": [{
                "inputID": "KEY_A",
                "mapping": [{
                    "actuationPoint": [4914, 13104],
                    "rapidTrigger": { "makeSensitivity": 10 }
                }]
            }]
        });

        assert_eq!(
            section_for_pointer(
                DeviceKind::Keyboard,
                "mappings",
                "/mappings/0/mapping/0/rapidTrigger/makeSensitivity",
                &profile,
            ),
            SectionId::KeyboardTrigger
        );
        assert_eq!(
            section_for_pointer(
                DeviceKind::Keyboard,
                "mappings",
                "/mappings/0/inputID",
                &profile,
            ),
            SectionId::KeyboardCustom
        );
    }
}
