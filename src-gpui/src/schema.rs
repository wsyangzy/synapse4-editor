use serde_json::Value;

/// 单键磁轴硬件原始行程刻度（16380 units = 1.00 mm；4914 = 0.30 mm，13104 = 0.80 mm）。
pub const RAW_ACTUATION_UNITS_PER_MM: f64 = 16380.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldMeta {
    pub title: &'static str,
    pub description: &'static str,
    pub unit: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldSource {
    DriverLabel,
    Supplemental,
    Untranslated,
}

/// Whether a JSON value contains a parameter worth presenting. Boolean false and numeric zero
/// are valid configuration values, while recursively empty containers are not.
pub fn has_content(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(_) | Value::Number(_) => true,
        Value::String(text) => !text.trim().is_empty(),
        Value::Array(items) => items.iter().any(has_content),
        Value::Object(fields) => fields.values().any(has_content),
    }
}

pub fn field_source(pointer: &str, key: &str, meta: &FieldMeta) -> FieldSource {
    if meta.title.is_empty() {
        return FieldSource::Untranslated;
    }

    let driver_labeled = matches!(
        pointer,
        "/dpi/x"
            | "/dpi/y"
            | "/dpiStages/enable"
            | "/dpiStages/active"
            | "/dpiStages/count"
            | "/pollingRate"
            | "/pollingRateWireless"
            | "/dynamicSensitivity/state"
            | "/dynamicSensitivity/mode"
            | "/rotation/isEnabled"
            | "/rotation/value"
            | "/actuationPoint/0"
            | "/actuationPoint/1"
            | "/bottomDeadzone/value"
            | "/brightness/isEnabled"
            | "/gamingMode/state"
            | "/switchOffLighting/isDisplayOn"
            | "/switchOffLighting/isIdleEnabled"
            | "/switchOffLighting/idleMinutes"
    ) || matches!(
        key,
        "dpi"
            | "dpiStages"
            | "pollingRate"
            | "pollingRateWireless"
            | "inGamePollingRate"
            | "selectedSensitivityMatcher"
            | "dynamicSensitivity"
            | "rotation"
            | "actuationPoint"
            | "continuousRapidTrigger"
            | "bottomDeadzone"
            | "snapTap"
            | "singleKeySnapTap"
            | "dualKeypressPriority"
            | "gamingMode"
            | "isWindowsKeyDisabled"
            | "isAltTabDisabled"
            | "isAltF4Disabled"
            | "isEnableKeyboardKeys"
            | "isGamepadOverride"
            | "brightness"
            | "quickEffects"
            | "switchOffLighting"
            | "lowPowerMode"
            | "powerSavingValue"
            | "rapidTrigger"
            | "isHyperShift"
            | "isEnableUpStroke"
    );

    if driver_labeled {
        FieldSource::DriverLabel
    } else {
        FieldSource::Supplemental
    }
}

pub fn source_details(key: &str, pointer: &str, value: &Value) -> String {
    let current_value = serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string());
    format!("原始参数：{key}\nJSON 路径：{pointer}\n当前值：\n{current_value}")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub pointer: String,
    pub top_key: String,
    pub title: String,
    #[allow(dead_code)]
    pub description: String,
    pub preview: String,
}

pub fn entries(value: &Value) -> Vec<(String, &Value)> {
    match value {
        Value::Object(items) => items.iter().map(|(k, v)| (k.clone(), v)).collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v))
            .collect(),
        _ => Vec::new(),
    }
}

pub fn child_path(parent: &str, key: &str) -> String {
    format!("{parent}/{}", key.replace('~', "~0").replace('/', "~1"))
}

pub fn clean_key_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "未分配".to_owned();
    }
    match trimmed {
        "KEY_SPACEBAR" => "SPACE".to_owned(),
        "KEY_LSHIFT" => "L SHIFT".to_owned(),
        "KEY_RSHIFT" => "R SHIFT".to_owned(),
        "KEY_LCTRL" => "L CTRL".to_owned(),
        "KEY_RCTRL" => "R CTRL".to_owned(),
        "KEY_LALT" => "L ALT".to_owned(),
        "KEY_RALT" => "R ALT".to_owned(),
        "KEY_ESCAPE" => "ESC".to_owned(),
        "KEY_ENTER" => "ENTER".to_owned(),
        "KEY_BACKSPACE" => "BKSP".to_owned(),
        "KEY_CAPSLOCK" => "CAPS".to_owned(),
        "KEY_TAB" => "TAB".to_owned(),
        "any" => "任意键".to_owned(),
        other => other
            .strip_prefix("KEY_")
            .unwrap_or(other)
            .replace('_', " "),
    }
}

pub const DEADZONE_OPTIONS: &[(&str, &str)] =
    &[("low", "响应式"), ("medium", "中等"), ("high", "稳定")];

pub fn deadzone_label(raw: &str) -> &str {
    DEADZONE_OPTIONS
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(raw))
        .map_or(raw, |(_, label)| *label)
}

pub fn snap_tap_mode_label(raw: &str) -> &str {
    match raw {
        "LAST_INPUT" => "最后的输入",
        "FIRST_INPUT" => "最先的输入",
        "NEUTRAL" => "中性（互抵）",
        other => other,
    }
}

pub fn raw_actuation_to_mm(raw: f64) -> f64 {
    ((raw / RAW_ACTUATION_UNITS_PER_MM) * 100.0).round() / 100.0
}

pub fn mm_to_raw_actuation(mm: f64) -> u64 {
    (mm.clamp(0.1, 4.0) * RAW_ACTUATION_UNITS_PER_MM).round() as u64
}

pub fn rapid_trigger_to_mm(raw: f64) -> f64 {
    ((raw / 10.0) * 10.0).round() / 10.0
}

pub fn mm_to_rapid_trigger(mm: f64) -> u64 {
    (mm.clamp(0.1, 1.0) * 10.0).round() as u64
}

pub fn describe(pointer: &str, key: &str, _value: &Value) -> FieldMeta {
    // 1. 精确/路径前缀上下文匹配（解决 "0"/"1"/"value"/"state"/"mode" 歧义）
    match pointer {
        "/dpi/x" => {
            return FieldMeta {
                title: "X 轴灵敏度",
                description: "水平方向每英寸点数",
                unit: Some("DPI"),
            };
        }
        "/dpi/y" => {
            return FieldMeta {
                title: "Y 轴灵敏度",
                description: "垂直方向每英寸点数",
                unit: Some("DPI"),
            };
        }
        "/dpiStages/enable" => {
            return FieldMeta {
                title: "启用多档位切换",
                description: "允许通过鼠标按键在预设 DPI 档位间切换",
                unit: None,
            };
        }
        "/dpiStages/active" => {
            return FieldMeta {
                title: "当前激活档位",
                description: "1 基档位编号，对应档位列表中的启用项",
                unit: None,
            };
        }
        "/dpiStages/count" => {
            return FieldMeta {
                title: "启用档位数量",
                description: "参与循环切换的档位总数",
                unit: Some("档"),
            };
        }
        "/inGamePollingRate/state" => {
            return FieldMeta {
                title: "轮询率智能切换",
                description: "在全屏模式下运行游戏时更改轮询率",
                unit: None,
            };
        }
        "/inGamePollingRate/wired" => {
            return FieldMeta {
                title: "游戏内有线轮询率",
                description: "USB 直连时游戏内目标回报率",
                unit: Some("Hz"),
            };
        }
        "/inGamePollingRate/wireless" => {
            return FieldMeta {
                title: "游戏内无线轮询率",
                description: "无线接收器模式下游戏内目标回报率",
                unit: Some("Hz"),
            };
        }
        "/rotation/isEnabled" => {
            return FieldMeta {
                title: "启用旋转角度校正",
                description: "按握姿偏角旋转传感器坐标系",
                unit: None,
            };
        }
        "/rotation/value" => {
            return FieldMeta {
                title: "旋转校正角度",
                description: "补偿手腕自然摆动方向与水平轴夹角",
                unit: Some("°"),
            };
        }
        "/actuationPoint/0" => {
            return FieldMeta {
                title: "触发行程配置 0",
                description: "配置文件中的第一个触发行程数值",
                unit: Some("mm"),
            };
        }
        "/actuationPoint/1" => {
            return FieldMeta {
                title: "触发行程配置 1",
                description: "配置文件中的第二个触发行程数值",
                unit: Some("mm"),
            };
        }
        "/bottomDeadzone/value" => {
            return FieldMeta {
                title: "开关的死区",
                description: "调整死区，使开关在完全按下时反应更灵敏或更稳定",
                unit: None,
            };
        }
        "/brightness/isEnabled" => {
            return FieldMeta {
                title: "启用背光灯光",
                description: "开关设备整体灯效输出",
                unit: None,
            };
        }
        "/brightness/value" => {
            return FieldMeta {
                title: "亮度",
                description: "背光整体发光强度",
                unit: Some("%"),
            };
        }
        "/gamingMode/state" => {
            return FieldMeta {
                title: "游戏模式",
                description: "启用后按下方策略屏蔽易误触系统快捷键",
                unit: None,
            };
        }
        "/dynamicSensitivity/state" => {
            return FieldMeta {
                title: "动态灵敏度",
                description: "根据鼠标移动速度动态调整传感器倍率输出",
                unit: None,
            };
        }
        "/dynamicSensitivity/mode" => {
            return FieldMeta {
                title: "曲线模式",
                description: "0 经典 / 1 自然 / 2 跳跃 / 3 自定义",
                unit: None,
            };
        }
        _ if pointer.starts_with("/gamingMode/customGameMode/combos/") => {
            let title = match key {
                "id" => "快捷键组合编号",
                "enabled" => "启用此组合",
                "key1" => "组合按键 1",
                "key2" => "组合按键 2",
                _ => "",
            };
            if !title.is_empty() {
                return FieldMeta {
                    title,
                    description: "游戏模式下禁用的自定义按键组合",
                    unit: None,
                };
            }
        }
        _ if pointer.starts_with("/snapTap/keyList/") => {
            let title = match key {
                "id" => "Snap Tap 组合编号",
                "key1" => "第一触发键",
                "key2" => "第二触发键",
                "mode" => "按键优先规则",
                _ => "",
            };
            if !title.is_empty() {
                return FieldMeta {
                    title,
                    description: "Snap Tap 使用的按键组合与触发顺序",
                    unit: None,
                };
            }
        }
        _ if pointer.starts_with("/mappings/") => {
            let title = match key {
                "inputID" => "输入按键标识",
                "inputType" => "输入类型",
                "outputType" => "映射输出类型",
                "keyboardGroup" => "输出按键组",
                "isDefault" => "使用默认映射",
                _ => "",
            };
            if !title.is_empty() {
                return FieldMeta {
                    title,
                    description: "当前设备配置中的键位映射字段",
                    unit: None,
                };
            }
        }
        _ => {}
    }

    if pointer.starts_with("/mappings/") && pointer.ends_with("/actuationPoint/0") {
        return FieldMeta {
            title: "单键行程原始刻度 0",
            description: "硬件原始刻度（16380 = 1.00 mm）",
            unit: None,
        };
    }
    if pointer.starts_with("/mappings/") && pointer.ends_with("/actuationPoint/1") {
        return FieldMeta {
            title: "单键行程原始刻度 1",
            description: "硬件原始刻度（16380 = 1.00 mm）",
            unit: None,
        };
    }

    // 2. 通用键名词典
    match key {
        "name" => FieldMeta {
            title: "配置名称",
            description: "该 Profile 在雷云 4 中显示的名称",
            unit: None,
        },
        "guid" => FieldMeta {
            title: "配置 GUID",
            description: "Profile 唯一标识符",
            unit: None,
        },
        "dpi" => FieldMeta {
            title: "灵敏度",
            description: "鼠标当前有效 X/Y 轴灵敏度",
            unit: Some("DPI"),
        },
        "dpiStages" => FieldMeta {
            title: "灵敏度等级",
            description: "多档位灵敏度循环配置",
            unit: None,
        },
        "stages" => FieldMeta {
            title: "档位列表",
            description: "各档位 DPI 与可见性",
            unit: None,
        },
        "independent" => FieldMeta {
            title: "独立 X/Y 轴",
            description: "允许分别设定横向与纵向 DPI",
            unit: None,
        },
        "visible" => FieldMeta {
            title: "循环显示",
            description: "是否在 DPI 键切换循环中可见",
            unit: None,
        },
        "pollingRate" => FieldMeta {
            title: "轮询率",
            description: "数据在一秒内的更新频率 (Hz)",
            unit: Some("Hz"),
        },
        "pollingRateWireless" => FieldMeta {
            title: "无线轮询率",
            description: "无线接收器回报频率 (Hz)",
            unit: Some("Hz"),
        },
        "inGamePollingRate" => FieldMeta {
            title: "轮询率智能切换",
            description: "在全屏模式下运行游戏时更改轮询率",
            unit: None,
        },
        "rotation" => FieldMeta {
            title: "旋转",
            description: "传感器握姿角度补偿",
            unit: Some("°"),
        },
        "selectedSensitivityMatcher" => FieldMeta {
            title: "灵敏度匹配",
            description: "从其他鼠标迁移的灵敏度匹配记录",
            unit: None,
        },
        "dynamicSensitivity" => FieldMeta {
            title: "动态灵敏度",
            description: "输入速度到传感器倍率的响应曲线",
            unit: None,
        },
        "customSensorAccelerations" => FieldMeta {
            title: "250 点硬件采样表",
            description: "由曲线控制点按单调三次样条重算生成",
            unit: None,
        },
        "templateId" => FieldMeta {
            title: "曲线模板编号",
            description: "雷云 4 内置曲线模板 ID",
            unit: None,
        },
        "actuationPoint" => FieldMeta {
            title: "触发",
            description: "设置激活击键操作的触发点",
            unit: Some("mm"),
        },
        "continuousRapidTrigger" => FieldMeta {
            title: "连续快速触发",
            description: "全局控制所有已开启快速触发的键位",
            unit: None,
        },
        "bottomDeadzone" => FieldMeta {
            title: "开关的死区",
            description: "调整死区，使开关在完全按下时反应更灵敏或更稳定",
            unit: None,
        },
        "calibratedKeys" => FieldMeta {
            title: "已校准按键",
            description: "经硬件行程校准记录的键位列表",
            unit: None,
        },
        "mappings" => FieldMeta {
            title: "按键映射",
            description: "单键改键、磁轴行程与 Rapid Trigger 配置",
            unit: None,
        },
        "sidePanelMappings" => FieldMeta {
            title: "侧键映射",
            description: "鼠标侧板按键自定义绑定",
            unit: None,
        },
        "snapTap" => FieldMeta {
            title: "SNAP TAP",
            description: "防止所选按键同时触发，后面按下的按键会覆盖前面按下的按键",
            unit: None,
        },
        "singleKeySnapTap" => FieldMeta {
            title: "SNAP FLEX",
            description: "最多可指定四个按键在松开断点时激活其输出",
            unit: None,
        },
        "dualKeypressPriority" => FieldMeta {
            title: "双键敲击优先",
            description: "保持选定一对移动按键激活，直到释放最初按下的按键",
            unit: None,
        },
        "interruptKey" => FieldMeta {
            title: "中断键配置",
            description: "设置可中断当前持续输出的触发键",
            unit: None,
        },
        "interruptionKey" => FieldMeta {
            title: "中断触发键",
            description: "触发中断的按键（any 表示任意键）",
            unit: None,
        },
        "gamingMode" => FieldMeta {
            title: "游戏模式",
            description: "在游戏模式开启时屏蔽系统快捷键与自定义组合键",
            unit: None,
        },
        "isWindowsKeyDisabled" => FieldMeta {
            title: "禁用 Windows 键",
            description: "防止误触弹出开始菜单",
            unit: None,
        },
        "isAltTabDisabled" => FieldMeta {
            title: "禁用 Alt + Tab",
            description: "防止误触切换应用窗口",
            unit: None,
        },
        "isAltF4Disabled" => FieldMeta {
            title: "禁用 Alt + F4",
            description: "防止误触关闭游戏窗口",
            unit: None,
        },
        "customGameMode" => FieldMeta {
            title: "自定义禁用快捷键",
            description: "游戏模式下额外屏蔽的组合键列表",
            unit: None,
        },
        "macro" => FieldMeta {
            title: "宏绑定",
            description: "Profile 内嵌宏映射表",
            unit: None,
        },
        "isEnableKeyboardKeys" => FieldMeta {
            title: "键盘输入直通",
            description: "即使按键已映射到摇杆控制操作，也允许键盘输入",
            unit: None,
        },
        "isGamepadOverride" => FieldMeta {
            title: "游戏手柄覆盖",
            description: "禁用已分配给游戏手柄功能的按键录入键盘输入",
            unit: None,
        },
        "quickEffects" => FieldMeta {
            title: "效果",
            description: "内置 Chroma 快速灯光效果预设",
            unit: None,
        },
        "selectedEffectId" => FieldMeta {
            title: "效果编号",
            description: "快速灯效预设 ID（保留原始整数）",
            unit: None,
        },
        "selectedEffectSetting" => FieldMeta {
            title: "灯效参数",
            description: "当前快速灯效的配色与附加参数",
            unit: None,
        },
        "color1" => FieldMeta {
            title: "主灯光颜色",
            description: "快速灯效主色 HEX",
            unit: None,
        },
        "brightness" => FieldMeta {
            title: "亮度",
            description: "设备背光开关与亮度百分比",
            unit: Some("%"),
        },
        "switchOffLighting" => FieldMeta {
            title: "关闭灯光",
            description: "显示器息屏或设备闲置时自动关闭灯光",
            unit: None,
        },
        "isDisplayOn" => FieldMeta {
            title: "息屏时关闭灯光",
            description: "显示器进入关闭状态时同步熄灯",
            unit: None,
        },
        "isIdleEnabled" => FieldMeta {
            title: "闲置后自动关闭灯光",
            description: "超过设定时间无操作后熄灭灯光",
            unit: None,
        },
        "idleMinutes" => FieldMeta {
            title: "闲置熄灯时长",
            description: "无操作触发熄灯的等待时间",
            unit: Some("分钟"),
        },
        "indicatorLedStatus" => FieldMeta {
            title: "状态指示灯模式",
            description: "鼠标 LED 状态指示逻辑编号",
            unit: None,
        },
        "lowPowerMode" => FieldMeta {
            title: "低能耗模式",
            description: "电量低于该百分比时自动切换低功耗模式",
            unit: Some("%"),
        },
        "powerSavingValue" => FieldMeta {
            title: "无线节能",
            description: "无操作后自动进入无线睡眠的时长",
            unit: Some("分钟"),
        },
        "rapidTrigger" => FieldMeta {
            title: "快速触发",
            description: "根据移动方向而不是固定点来触发和重置按键",
            unit: None,
        },
        "makeSensitivity" => FieldMeta {
            title: "下击触发灵敏度",
            description: "按下触发所需的行程变化（0.1 mm 单位）",
            unit: Some("0.1mm"),
        },
        "breakSensitivity" => FieldMeta {
            title: "上收重置灵敏度",
            description: "抬起重置所需的行程变化（0.1 mm 单位）",
            unit: Some("0.1mm"),
        },
        "isEnableUpStroke" => FieldMeta {
            title: "独立的上收/下击灵敏度",
            description: "分别设置按下触发与抬起重置灵敏度",
            unit: None,
        },
        "isHyperShift" => FieldMeta {
            title: "HyperShift 副层",
            description: "按住 HyperShift 键时激活的副层配置",
            unit: None,
        },
        "enable" | "enabled" | "isEnabled" => FieldMeta {
            title: "启用",
            description: "功能开关状态",
            unit: None,
        },
        _ => FieldMeta {
            title: "",
            description: "",
            unit: None,
        },
    }
}

#[allow(dead_code)]
pub fn display_title(pointer: &str, key: &str, value: &Value) -> String {
    let meta = describe(pointer, key, value);
    if meta.title.is_empty() {
        key.to_owned()
    } else {
        meta.title.to_owned()
    }
}

pub fn format_preview(pointer: &str, key: &str, value: &Value) -> String {
    if pointer == "/bottomDeadzone/value"
        && let Some(s) = value.as_str()
    {
        return format!("{} ({s})", deadzone_label(s));
    }
    match value {
        Value::Bool(b) => if *b { "开启" } else { "关闭" }.to_owned(),
        Value::Number(n) => {
            let meta = describe(pointer, key, value);
            if let Some(unit) = meta.unit {
                format!("{n} {unit}")
            } else {
                n.to_string()
            }
        }
        Value::String(s) => {
            if s.is_empty() {
                "空字符串".to_owned()
            } else {
                s.clone()
            }
        }
        Value::Array(items) => format!("{} 项", items.len()),
        Value::Object(map) => format!("{} 个字段", map.len()),
        Value::Null => "null".to_owned(),
    }
}

/// 递归检索 Profile 内所有匹配中文标题、中文说明或原始键路径的字段（跳过 250 点采样数组）。
pub fn search_profile(profile: &Value, query: &str) -> Vec<SearchHit> {
    fn visit(value: &Value, parent: &str, top_key: &str, q: &str, hits: &mut Vec<SearchHit>) {
        for (key, child) in entries(value) {
            if hits.len() >= 80 {
                return;
            }
            if matches!(key.as_str(), "customSensorAccelerations" | "points") {
                continue;
            }
            let pointer = child_path(parent, &key);
            let root_key = if top_key.is_empty() {
                key.as_str()
            } else {
                top_key
            };
            let meta = describe(&pointer, &key, child);
            let title = if meta.title.is_empty() {
                key.clone()
            } else {
                meta.title.to_owned()
            };
            let matched = q.is_empty()
                || key.to_lowercase().contains(q)
                || pointer.to_lowercase().contains(q)
                || title.to_lowercase().contains(q)
                || meta.description.to_lowercase().contains(q);
            if matched {
                hits.push(SearchHit {
                    pointer: pointer.clone(),
                    top_key: root_key.to_owned(),
                    title,
                    description: meta.description.to_owned(),
                    preview: format_preview(&pointer, &key, child),
                });
                if hits.len() >= 80 {
                    return;
                }
            }
            if child.is_object() || child.as_array().is_some_and(|a| a.len() <= 20) {
                visit(child, &pointer, root_key, q, hits);
            }
        }
    }

    let q = query.trim().to_lowercase();
    let mut hits = Vec::new();
    visit(profile, "", "", &q, &mut hits);
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn resolves_context_sensitive_paths() {
        assert_eq!(
            describe("/actuationPoint/0", "0", &json!(1.2)).title,
            "触发行程配置 0"
        );
        assert_eq!(
            describe("/actuationPoint/1", "1", &json!(1.2)).title,
            "触发行程配置 1"
        );
        assert_eq!(describe("/dpi/x", "x", &json!(800)).title, "X 轴灵敏度");
        assert_eq!(
            describe("/bottomDeadzone/value", "value", &json!("medium")).title,
            "开关的死区"
        );
        assert_eq!(
            describe("/mappings/KEY_A/actuationPoint/0", "0", &json!(4914)).title,
            "单键行程原始刻度 0"
        );
        assert_eq!(
            describe("/mappings/KEY_A/actuationPoint/1", "1", &json!(13104)).title,
            "单键行程原始刻度 1"
        );
        assert_eq!(display_title("/dpi/y", "y", &json!(800)), "Y 轴灵敏度");
        assert_eq!(display_title("/unknown", "unknown", &json!(1)), "unknown");
    }

    #[test]
    fn maps_official_deadzone_and_snap_tap_enums() {
        assert_eq!(deadzone_label("low"), "响应式");
        assert_eq!(deadzone_label("medium"), "中等");
        assert_eq!(deadzone_label("high"), "稳定");
        assert_eq!(deadzone_label("custom_unknown"), "custom_unknown");
        assert_eq!(snap_tap_mode_label("LAST_INPUT"), "最后的输入");
        assert_eq!(snap_tap_mode_label("FIRST_INPUT"), "最先的输入");
        assert_eq!(snap_tap_mode_label("NEUTRAL"), "中性（互抵）");
        assert_eq!(snap_tap_mode_label("CUSTOM"), "CUSTOM");
    }

    #[test]
    fn distinguishes_driver_labels_from_supplemental_and_untranslated_fields() {
        let official = describe("/pollingRate", "pollingRate", &json!(1000));
        let brightness_value = describe("/brightness/value", "value", &json!(75));
        let supplemental = describe(
            "/gamingMode/customGameMode/combos/0/key1",
            "key1",
            &json!("KEY_F10"),
        );
        let unknown = describe("/deviceVariantSetting", "deviceVariantSetting", &json!(1));

        assert_eq!(official.title, "轮询率");
        assert_eq!(describe("/dpi", "dpi", &json!({})).title, "灵敏度");
        assert_eq!(
            describe("/dynamicSensitivity", "dynamicSensitivity", &json!({})).title,
            "动态灵敏度"
        );
        assert_eq!(describe("/rotation", "rotation", &json!({})).title, "旋转");
        assert_eq!(
            describe("/brightness", "brightness", &json!({})).title,
            "亮度"
        );
        assert_eq!(
            describe("/quickEffects", "quickEffects", &json!({})).title,
            "效果"
        );
        assert_eq!(
            describe("/inGamePollingRate", "inGamePollingRate", &json!({})).title,
            "轮询率智能切换"
        );
        assert_eq!(
            describe("/switchOffLighting", "switchOffLighting", &json!({})).title,
            "关闭灯光"
        );
        assert_eq!(
            describe("/lowPowerMode", "lowPowerMode", &json!(30)).title,
            "低能耗模式"
        );
        assert_eq!(
            describe("/powerSavingValue", "powerSavingValue", &json!(5)).title,
            "无线节能"
        );
        assert_eq!(
            field_source("/pollingRate", "pollingRate", &official),
            FieldSource::DriverLabel
        );
        assert_eq!(
            field_source("/brightness/value", "value", &brightness_value),
            FieldSource::Supplemental
        );
        assert_eq!(supplemental.title, "组合按键 1");
        assert_eq!(
            field_source(
                "/gamingMode/customGameMode/combos/0/key1",
                "key1",
                &supplemental
            ),
            FieldSource::Supplemental
        );
        let effect_id = describe(
            "/quickEffects/selectedEffectId",
            "selectedEffectId",
            &json!(3),
        );
        assert_eq!(
            field_source(
                "/quickEffects/selectedEffectId",
                "selectedEffectId",
                &effect_id
            ),
            FieldSource::Supplemental
        );
        let indicator = describe("/indicatorLedStatus", "indicatorLedStatus", &json!(1));
        assert_eq!(
            field_source("/indicatorLedStatus", "indicatorLedStatus", &indicator),
            FieldSource::Supplemental
        );
        assert_eq!(
            field_source("/deviceVariantSetting", "deviceVariantSetting", &unknown),
            FieldSource::Untranslated
        );
    }

    #[test]
    fn source_details_keep_raw_key_pointer_and_value() {
        let pointer = child_path("/deviceVariantSetting", "vendor/field");
        assert_eq!(
            source_details("vendor/field", &pointer, &json!({"active": false})),
            "原始参数：vendor/field\nJSON 路径：/deviceVariantSetting/vendor~1field\n当前值：\n{\n  \"active\": false\n}"
        );
    }

    #[test]
    fn detects_empty_values_without_dropping_false_or_zero() {
        assert!(!has_content(&Value::Null));
        assert!(!has_content(&json!("  ")));
        assert!(!has_content(&json!([])));
        assert!(!has_content(
            &json!({"empty": [] , "nested": {"value": null}})
        ));
        assert!(has_content(&json!(false)));
        assert!(has_content(&json!(0)));
        assert!(has_content(&json!({"enabled": false})));
    }

    #[test]
    fn converts_magnetic_raw_actuation_units_accurately() {
        assert_eq!(raw_actuation_to_mm(4914.0), 0.30);
        assert_eq!(raw_actuation_to_mm(3276.0), 0.20);
        assert_eq!(raw_actuation_to_mm(13104.0), 0.80);
        assert_eq!(raw_actuation_to_mm(19656.0), 1.20);
        assert_eq!(mm_to_raw_actuation(0.30), 4914);
        assert_eq!(mm_to_raw_actuation(0.20), 3276);
        assert_eq!(mm_to_raw_actuation(0.80), 13104);
        assert_eq!(mm_to_raw_actuation(1.20), 19656);
        assert_eq!(rapid_trigger_to_mm(3.0), 0.3);
        assert_eq!(mm_to_rapid_trigger(0.3), 3);
    }

    #[test]
    fn cleans_key_names_and_searches_chinese_and_raw_keys() {
        assert_eq!(clean_key_name("KEY_SPACEBAR"), "SPACE");
        assert_eq!(clean_key_name("KEY_LSHIFT"), "L SHIFT");
        assert_eq!(clean_key_name("KEY_A"), "A");
        assert_eq!(clean_key_name("any"), "任意键");
        assert_eq!(clean_key_name("   "), "未分配");
        let profile = json!({
            "isEnableKeyboardKeys": true,
            "bottomDeadzone": { "value": "medium" },
            "pollingRate": 8000,
            "dynamicSensitivity": {
                "points": [{ "x": 0.0, "y": 1.0 }],
                "customSensorAccelerations": [1.0, 2.0]
            }
        });
        let hits = search_profile(&profile, "直通");
        assert!(hits.iter().any(|h| h.pointer == "/isEnableKeyboardKeys"));
        let hits2 = search_profile(&profile, "deadzone");
        assert!(hits2.iter().any(|h| h.pointer == "/bottomDeadzone"));
        let dz_hit = hits2
            .iter()
            .find(|h| h.pointer == "/bottomDeadzone/value")
            .expect("deadzone value hit");
        assert_eq!(dz_hit.preview, "中等 (medium)");
        let all = search_profile(&profile, "");
        assert!(!all.iter().any(|h| h.pointer.contains("points")));
        let skipped = "customSensorAccelerations";
        assert!(!all.iter().any(|h| h.pointer.contains(skipped)));
    }
}
