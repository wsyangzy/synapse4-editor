use serde_json::Value;

pub const SECTIONS: &[&str] = &[
    "性能与传感",
    "动态灵敏度",
    "按键与自定义",
    "灯光与指示灯",
    "电源与节能",
    "配置元数据",
    "其他配置",
];
pub const CURVE: usize = 1;

pub fn section(key: &str, value: &Value) -> usize {
    match key {
        "dynamicSensitivity" if value.get("points").is_some_and(Value::is_array) => CURVE,
        "dynamicSensitivity"
        | "dpi"
        | "dpiStages"
        | "pollingRate"
        | "pollingRateWireless"
        | "inGamePollingRate"
        | "rotation"
        | "selectedSensitivityMatcher"
        | "actuationPoint"
        | "continuousRapidTrigger"
        | "bottomDeadzone"
        | "calibratedKeys" => 0,
        "mappings"
        | "sidePanelMappings"
        | "snapTap"
        | "singleKeySnapTap"
        | "dualKeypressPriority"
        | "interruptKey"
        | "gamingMode"
        | "macro"
        | "isEnableKeyboardKeys"
        | "isGamepadOverride" => 2,
        "quickEffects" | "brightness" | "switchOffLighting" | "indicatorLedStatus" => 3,
        "lowPowerMode" | "powerSavingValue" => 4,
        "name" | "guid" => 5,
        _ => 6,
    }
}

pub fn label(key: &str) -> &str {
    match key {
        "name" => "配置名称",
        "guid" => "配置 GUID",
        "dpi" => "当前 DPI",
        "dpiStages" => "DPI 档位",
        "stages" => "档位列表",
        "pollingRate" => "有线轮询率",
        "pollingRateWireless" => "无线轮询率",
        "inGamePollingRate" => "游戏内轮询率",
        "rotation" => "旋转角度校正",
        "selectedSensitivityMatcher" => "灵敏度匹配器",
        "dynamicSensitivity" => "动态灵敏度",
        "actuationPoint" => "触发点",
        "continuousRapidTrigger" => "连续快速触发",
        "bottomDeadzone" => "底部死区",
        "calibratedKeys" => "已校准按键",
        "mappings" => "按键映射",
        "sidePanelMappings" => "侧键映射",
        "snapTap" => "Razer Snap Tap",
        "singleKeySnapTap" => "单键 Snap Tap",
        "dualKeypressPriority" => "双键优先级",
        "interruptKey" => "中断键配置",
        "gamingMode" => "游戏模式",
        "macro" => "宏绑定",
        "isEnableKeyboardKeys" => "启用键盘输出",
        "isGamepadOverride" => "手柄覆盖",
        "quickEffects" => "快速灯效",
        "brightness" => "灯光亮度",
        "switchOffLighting" => "自动关灯",
        "indicatorLedStatus" => "指示灯状态",
        "lowPowerMode" => "低电量阈值",
        "powerSavingValue" => "无线休眠",
        "enable" | "enabled" | "isEnabled" => "启用",
        "visible" => "显示",
        "wired" => "有线",
        "wireless" => "无线",
        "rapidTrigger" => "快速触发",
        "makeSensitivity" => "按下灵敏度",
        "breakSensitivity" => "抬起灵敏度",
        _ => key,
    }
}

pub fn entries(value: &Value) -> Vec<(String, &Value)> {
    match value {
        Value::Object(items) => items
            .iter()
            .map(|(key, item)| (key.clone(), item))
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(index, item)| (index.to_string(), item))
            .collect(),
        _ => Vec::new(),
    }
}

pub fn child_path(parent: &str, key: &str) -> String {
    format!("{parent}/{}", key.replace('~', "~0").replace('/', "~1"))
}
