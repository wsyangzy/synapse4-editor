# Synapse 4 原生 GPUI 编辑器前端重塑实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
>
> **工程纪律提醒**：
> - 严禁主动执行 `git commit`、`git push` 或切换分支（除非用户明确指令）。
> - 所有 `cargo` 命令（`fmt` / `check` / `clippy` / `test` / `build`）均受 `verify-rust.md` 约束：默认仅作为验收命令列出交由用户执行，除非用户当轮明确授权运行。
> - `crates/synapse4-core/` 与 `src-tauri/src/services/` 保持零改动。

## 当前布局决策（2026-12-08）

用户要求按照 fixtures/synapse4/driver_interface/ 中的驱动截图调整菜单、页面内容与布局，并按最新反馈移除键盘校准页。键盘顶部菜单为「自定义 / 触发 / 灯光」，鼠标为「自定义 / 性能 / 电源 / 校准 / 高级」。产品名位于胶囊菜单上方，页面统一纵向滚动，宽窗口采用双列设置。键盘图仅放在触发页，键帽显示按下触发点，按下触发点与抬起重置点的水平滑杆放在同一键盘边框内。

用户已授权全部修改完成后仅做编译验证，实际样式、控件操作、文件保存与驱动导入由用户按本文末尾清单确认。下文历史 Task 的代码、旧布局与旧检查记录保留，当前要求以本节、更新后的设计规格及最新实施记录为准。

**Goal**。将 `src-gpui/` 重构为基于 `gpui-component` 的暗黑硬件工作台，采用方案 1「顶部控制台 + 模块分页」，并对齐鼠键驱动菜单、页面布局与路径感知中文参数词典。

**Architecture:** 将 `gpui` / `gpui_platform` 对齐至 `gpui-component 0.5.2`（Zed rev `1d217ee3...`），用 `Root` + `TitleBar` + `Sheet` + `Dialog` + `Notification` + `Switch` + `Input` + `Slider` + `ColorPicker` + `ScrollableElement` 替换旧手写控件与全屏弹窗；拆解 2,278 行 `editor.rs` 为 `theme.rs`、`device.rs`、`schema.rs`、`chart.rs`、`panels/*` 和瘦身后的 `editor.rs`。

**Tech Stack:** Rust 2024 (1.100.0)、GPUI (`zed` rev `1d217ee39d381ac101b7cf49d3d22451ac1093fe`)、`gpui-component` + `gpui-component-assets` (rev `f5d9ab30c31ebbd01dd3787d51499743e0d6043d`)、`serde_json`、`synapse4-core`。

**Design Spec:** `docs/superpowers/specs/2026-12-04-gpui-hardware-ui-design.md`

---

## 文件变更总览

| 操作 | 路径 | 职责 |
|---|---|---|
| Modify | `src-gpui/Cargo.toml` | 对齐 `gpui`/`gpui_platform`，引入 `gpui-component` 与 `gpui-component-assets`，移除 `unicode-segmentation` |
| Modify | `src-gpui/src/main.rs` | 组合 `AppAssets`、初始化 `gpui_component` 与暗黑硬件主题、`Root` 包装窗口 |
| Modify | `src-gpui/src/document.rs` | 补充只读辅助方法 `can_undo` / `can_redo` / `undo_len`，保留读写/撤销/MD5 契约 |
| Create | `src-gpui/src/schema.rs` | 上下文路径感知中文语义词典、官方枚举映射、键名清洗、磁轴刻度换算、全局搜索索引 + 单元测试 |
| Create | `src-gpui/src/device.rs` | 设备族识别、USB PID 型号兜底表、鼠键固定驱动菜单与路径路由 |
| Modify | `src-gpui/src/theme.rs` | Obsidian Hardware 暗黑主题覆写 + 雷蛇驱动级复用构件（绿字标题面板、轮询率方格、胶囊切换、检查器行、步进条） |
| Modify | `src-gpui/src/chart.rs` | 示波器风格动态曲线画布（暗黑网格、1.0× 基准线、渐层填充、悬浮十字线、坐标浮标）+ 单元测试 |
| Create | `src-gpui/src/panels/mod.rs` | 面板模块导出与共享回调辅助 |
| Create | `src-gpui/src/panels/chrome.rs` | 集成 `TitleBar`、92px 产品名与胶囊菜单区、底部状态栏 |
| Create | `src-gpui/src/panels/empty.rs` | 暗黑极简硬件待机拖放台 |
| Create | `src-gpui/src/panels/drawers.rs` | 右侧 `Sheet`（MD5 校验、250 点采样表、全局搜索 `Ctrl+K`、JSON 抽屉）、`Dialog` 关闭确认、`Notification` Toast |
| Create | `src-gpui/src/panels/mouse_sensor.rs` | 鼠标 X/Y DPI 与档位参数行、轮询率、灵敏度匹配和高级页角度校正 |
| Create | `src-gpui/src/panels/mouse_curve.rs` | 鼠标动态灵敏度曲线卡片 + 可展开右侧控制点精确数值表 |
| Create | `src-gpui/src/panels/keyboard_visual.rs` | 键盘精简交互式 TKL 键位轮廓图 + `[ 标准 \| Hypershift ]` 层切换 |
| Create | `src-gpui/src/panels/keyboard_magnetic.rs` | 上方键盘与下方双列触发参数、RT 双滑杆、全局连续 RT、自定义页死区与轮询率 |
| Create | `src-gpui/src/panels/keyboard_competitive.rs` | Snap Tap、Snap Flex、双键敲击优先、中断键、游戏模式（含组合 1~3）、游戏手柄输入自定义 |
| Create | `src-gpui/src/panels/lighting_power.rs` | 跨设备灯光（亮度/快速灯效/`ColorPicker`/自动熄灯）与无线电源（低电量/休眠/指示灯） |
| Create | `src-gpui/src/panels/generic_fields.rs` | 配置元数据（`name` / `guid`）与任意扩展/未知字段无损检查器 |
| Modify | `src-gpui/src/editor.rs` | 模块分页、页内滚动、搜索跳页与键位定位、内联输入、文件保护与快捷键 |
| Delete | `src-gpui/src/field.rs` | 被 `schema.rs` + `device.rs` 取代 |
| Delete | `src-gpui/src/input.rs` | 被 `gpui_component::input::{Input, InputState}` 取代 |

---

### Task 1: 对齐依赖、补充 `document.rs` 历史查询并更新 `main.rs` 入口骨架

**Files:**
- Modify: `src-gpui/Cargo.toml`
- Modify: `src-gpui/src/document.rs`
- Modify: `src-gpui/src/main.rs`

- [x] **Step 1: 更新 `src-gpui/Cargo.toml` 对齐 `gpui` 并接入 `gpui-component`**

将 `src-gpui/Cargo.toml` 更新为：

```toml
[package]
name = "synapse4-editor"
version.workspace = true
edition.workspace = true
license.workspace = true
build = "build.rs"

[dependencies]
gpui = { git = "https://github.com/zed-industries/zed", rev = "1d217ee39d381ac101b7cf49d3d22451ac1093fe", default-features = false }
gpui_platform = { git = "https://github.com/zed-industries/zed", rev = "1d217ee39d381ac101b7cf49d3d22451ac1093fe", default-features = false }
gpui-component = { git = "https://github.com/longbridge/gpui-component", rev = "f5d9ab30c31ebbd01dd3787d51499743e0d6043d" }
gpui-component-assets = { git = "https://github.com/longbridge/gpui-component", rev = "f5d9ab30c31ebbd01dd3787d51499743e0d6043d" }
serde_json = "1"
tempfile = "3"
synapse4-core = { path = "../crates/synapse4-core" }

[build-dependencies]
winresource = "0.1"
```

- [x] **Step 2: 在 `src-gpui/src/document.rs` 补充只读撤销栈查询辅助方法**

在 `impl Document` 中 `dirty(&self)` 之后添加：

```rust
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }
```

- [x] **Step 3: 更新 `src-gpui/src/main.rs` 接入 `AppAssets` 委托、`gpui_component::init`、`Root` 与 `TitleBar`**

```rust
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod chart;
mod device;
mod document;
mod editor;
mod panels;
mod schema;
mod theme;

#[path = "../../src-tauri/src/services/backup.rs"]
mod backup;
#[path = "../../src-tauri/src/services/startup.rs"]
mod startup;

use gpui::{
    App, AssetSource, Bounds, QuitMode, SharedString, WindowBounds, WindowOptions, point,
    prelude::*, px, size,
};
use gpui_component::{Root, TitleBar};
use std::borrow::Cow;

struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if path == "app-icon.ico" {
            return Ok(Some(Cow::Borrowed(include_bytes!(
                "../../src-tauri/icons/icon.ico"
            ))));
        }
        gpui_component_assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        gpui_component_assets::Assets.list(path)
    }
}

fn main() {
    let log = startup::StartupLog::initialize();
    log.record("initializing GPUI + gpui-component");
    let startup_path = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    gpui_platform::application()
        .with_assets(AppAssets)
        .run(move |cx: &mut App| {
            gpui_component::init(cx);
            theme::apply_obsidian_hardware_theme(cx);
            editor::bind_keys(cx);
            cx.set_quit_mode(QuitMode::LastWindowClosed);

            let work_area = cx.primary_display().map(|display| display.visible_bounds());
            if let Some(area) = work_area {
                log.record(&format!(
                    "display work area={}x{}",
                    f32::from(area.size.width),
                    f32::from(area.size.height),
                ));
            }
            let window_size = work_area.map_or(size(px(1240.), px(820.)), |area| {
                size(
                    px(1240_f32.min((f32::from(area.size.width) - 32.).max(400.))),
                    px(820_f32.min((f32::from(area.size.height) - 32.).max(300.))),
                )
            });
            let min_size = size(
                px(860_f32.min(f32::from(window_size.width))),
                px(580_f32.min(f32::from(window_size.height))),
            );
            let bounds = work_area.map_or_else(
                || Bounds::centered(None, window_size, cx),
                |area| {
                    Bounds::new(
                        area.origin
                            + point(
                                (area.size.width - window_size.width) / 2.,
                                (area.size.height - window_size.height) / 2.,
                            ),
                        window_size,
                    )
                },
            );
            let window_log = log.clone();
            let opened = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(min_size),
                    titlebar: Some(TitleBar::title_bar_options()),
                    app_id: Some("io.synapse4.editor".into()),
                    ..Default::default()
                },
                move |window, cx| {
                    let viewport = window.viewport_size();
                    window_log.record(&format!(
                        "window viewport={}x{} scale={}",
                        f32::from(viewport.width),
                        f32::from(viewport.height),
                        window.scale_factor(),
                    ));
                    let editor = cx.new(|cx| editor::Editor::new(startup_path, window, cx));
                    let weak = editor.downgrade();
                    window.on_window_should_close(cx, move |window, cx| {
                        weak.update(cx, |editor, cx| editor.should_close(window, cx))
                            .unwrap_or(true)
                    });
                    editor.update(cx, |editor, cx| editor.focus(window, cx));
                    cx.new(|cx| Root::new(editor, window, cx))
                },
            );
            match opened {
                Ok(_) => {
                    log.record("GPUI window opened");
                    cx.activate(true);
                }
                Err(error) => {
                    log.record(&format!("GPUI window creation failed: {error:#}"));
                    cx.quit();
                }
            }
        });
}
```

> 说明：`main.rs` 引用了后续任务创建的 `device`、`panels`、`schema` 模块，完整编译将在 Task 10 全部模块就位后验证（Task 2~5 的纯模块逻辑可先通过独立单测或全量构建后验证）。

---

### Task 2: 实现路径感知中文语义词典与搜索索引（`src-gpui/src/schema.rs`）

**Files:**
- Create: `src-gpui/src/schema.rs`

- [x] **Step 1: 创建 `src-gpui/src/schema.rs` 实现词典、枚举映射、磁轴刻度换算、搜索索引与完整单元测试**

```rust
use serde_json::Value;

/// 单键磁轴硬件原始行程刻度（16380 units = 1.00 mm；4914 = 0.30 mm，13104 = 0.80 mm）。
pub const RAW_ACTUATION_UNITS_PER_MM: f64 = 16380.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldMeta {
    pub title: &'static str,
    pub description: &'static str,
    pub unit: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub pointer: String,
    pub top_key: String,
    pub title: String,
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

pub const DEADZONE_OPTIONS: &[(&str, &str)] = &[
    ("low", "响应式"),
    ("medium", "中等"),
    ("high", "稳定"),
];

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
                title: "游戏内智能轮询率",
                description: "进入游戏时自动切换到目标轮询率（0 关闭 / 1 开启）",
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
                title: "按下触发点",
                description: "设置激活击键操作的按下行程深度",
                unit: Some("mm"),
            };
        }
        "/actuationPoint/1" => {
            return FieldMeta {
                title: "抬起重置点",
                description: "设置按键回弹释放触发的复位行程",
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
                title: "灯光亮度",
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
        _ => {}
    }

    if pointer.starts_with("/mappings/") && pointer.ends_with("/actuationPoint/0") {
        return FieldMeta {
            title: "单键按下触发刻度",
            description: "硬件原始刻度（16380 = 1.00 mm）",
            unit: None,
        };
    }
    if pointer.starts_with("/mappings/") && pointer.ends_with("/actuationPoint/1") {
        return FieldMeta {
            title: "单键抬起重置刻度",
            description: "硬件原始刻度（16380 = 1.00 mm）",
            unit: None,
        };
    }

    // 2. 通用键名词典
    match key {
        "name" => FieldMeta { title: "配置名称", description: "该 Profile 在雷云 4 中显示的名称", unit: None },
        "guid" => FieldMeta { title: "配置 GUID", description: "Profile 唯一标识符", unit: None },
        "dpi" => FieldMeta { title: "当前 DPI", description: "鼠标当前有效 X/Y 轴灵敏度", unit: Some("DPI") },
        "dpiStages" => FieldMeta { title: "DPI 档位", description: "多档位灵敏度循环配置", unit: None },
        "stages" => FieldMeta { title: "档位列表", description: "各档位 DPI 与可见性", unit: None },
        "independent" => FieldMeta { title: "独立 X/Y 轴", description: "允许分别设定横向与纵向 DPI", unit: None },
        "visible" => FieldMeta { title: "循环显示", description: "是否在 DPI 键切换循环中可见", unit: None },
        "pollingRate" => FieldMeta { title: "有线轮询率", description: "数据在一秒内的更新频率 (Hz)", unit: Some("Hz") },
        "pollingRateWireless" => FieldMeta { title: "无线轮询率", description: "无线接收器回报频率 (Hz)", unit: Some("Hz") },
        "inGamePollingRate" => FieldMeta { title: "游戏内轮询率", description: "游戏运行时自动应用的轮询率策略", unit: None },
        "rotation" => FieldMeta { title: "旋转角度校正", description: "传感器握姿角度补偿", unit: Some("°") },
        "selectedSensitivityMatcher" => FieldMeta { title: "灵敏度匹配器", description: "从其他鼠标迁移的灵敏度匹配记录", unit: None },
        "dynamicSensitivity" => FieldMeta { title: "动态灵敏度", description: "输入速度到传感器倍率的响应曲线", unit: None },
        "customSensorAccelerations" => FieldMeta { title: "250 点硬件采样表", description: "由曲线控制点按单调三次样条重算生成", unit: None },
        "templateId" => FieldMeta { title: "模板编号", description: "雷云 4 内置曲线模板 ID", unit: None },
        "actuationPoint" => FieldMeta { title: "触发", description: "设置激活击键操作的触发点", unit: Some("mm") },
        "continuousRapidTrigger" => FieldMeta { title: "CONTINUOUS RAPID TRIGGER", description: "向下按某键时激活按键触发，并在按键复位时重置该键", unit: None },
        "bottomDeadzone" => FieldMeta { title: "开关的死区", description: "调整死区，使开关在完全按下时反应更灵敏或更稳定", unit: None },
        "calibratedKeys" => FieldMeta { title: "已校准按键", description: "经硬件行程校准记录的键位列表", unit: None },
        "mappings" => FieldMeta { title: "按键映射", description: "单键改键、磁轴行程与 Rapid Trigger 配置", unit: None },
        "sidePanelMappings" => FieldMeta { title: "侧键映射", description: "鼠标侧板按键自定义绑定", unit: None },
        "snapTap" => FieldMeta { title: "SNAP TAP", description: "防止所选按键同时触发，后面按下的按键会覆盖前面按下的按键", unit: None },
        "singleKeySnapTap" => FieldMeta { title: "SNAP FLEX", description: "最多可指定四个按键在松开断点时激活其输出", unit: None },
        "dualKeypressPriority" => FieldMeta { title: "双键敲击优先", description: "保持选定一对移动按键激活，直到释放最初按下的按键", unit: None },
        "interruptKey" => FieldMeta { title: "中断键配置", description: "设置可中断当前持续输出的触发键", unit: None },
        "interruptionKey" => FieldMeta { title: "中断触发键", description: "触发中断的按键（any 表示任意键）", unit: None },
        "gamingMode" => FieldMeta { title: "游戏模式", description: "在游戏模式开启时屏蔽系统快捷键与自定义组合键", unit: None },
        "isWindowsKeyDisabled" => FieldMeta { title: "禁用 Windows 键", description: "防止误触弹出开始菜单", unit: None },
        "isAltTabDisabled" => FieldMeta { title: "禁用 Alt + Tab", description: "防止误触切换应用窗口", unit: None },
        "isAltF4Disabled" => FieldMeta { title: "禁用 Alt + F4", description: "防止误触关闭游戏窗口", unit: None },
        "customGameMode" => FieldMeta { title: "自定义禁用快捷键", description: "游戏模式下额外屏蔽的组合键列表", unit: None },
        "macro" => FieldMeta { title: "宏绑定", description: "Profile 内嵌宏映射表", unit: None },
        "isEnableKeyboardKeys" => FieldMeta { title: "键盘输入直通", description: "即使按键已映射到摇杆控制操作，也允许键盘输入", unit: None },
        "isGamepadOverride" => FieldMeta { title: "游戏手柄覆盖", description: "禁用已分配给游戏手柄功能的按键录入键盘输入", unit: None },
        "quickEffects" => FieldMeta { title: "快速灯效", description: "内置 Chroma 快速灯光效果预设", unit: None },
        "selectedEffectId" => FieldMeta { title: "灯效模式编号", description: "快速灯效预设 ID（保留原始整数）", unit: None },
        "selectedEffectSetting" => FieldMeta { title: "灯效参数", description: "当前快速灯效的配色与附加参数", unit: None },
        "color1" => FieldMeta { title: "主灯光颜色", description: "快速灯效主色 HEX", unit: None },
        "brightness" => FieldMeta { title: "灯光亮度", description: "设备背光开关与亮度百分比", unit: Some("%") },
        "switchOffLighting" => FieldMeta { title: "自动熄灯", description: "显示器息屏或设备闲置时自动关闭灯光", unit: None },
        "isDisplayOn" => FieldMeta { title: "息屏时关闭灯光", description: "显示器进入关闭状态时同步熄灯", unit: None },
        "isIdleEnabled" => FieldMeta { title: "闲置后自动关闭灯光", description: "超过设定时间无操作后熄灭灯光", unit: None },
        "idleMinutes" => FieldMeta { title: "闲置熄灯时长", description: "无操作触发熄灯的等待时间", unit: Some("分钟") },
        "indicatorLedStatus" => FieldMeta { title: "状态指示灯模式", description: "鼠标 LED 状态指示逻辑编号", unit: None },
        "lowPowerMode" => FieldMeta { title: "低电量省电阈值", description: "电量低于该百分比时自动切换低功耗模式", unit: Some("%") },
        "powerSavingValue" => FieldMeta { title: "无线闲置休眠", description: "无操作后自动进入无线睡眠的时长", unit: Some("分钟") },
        "rapidTrigger" => FieldMeta { title: "RAPID TRIGGER", description: "根据移动方向而不是固定点来触发和重置按键", unit: None },
        "makeSensitivity" => FieldMeta { title: "下击触发灵敏度", description: "按下触发所需的行程变化（0.1 mm 单位）", unit: Some("0.1mm") },
        "breakSensitivity" => FieldMeta { title: "上收重置灵敏度", description: "抬起重置所需的行程变化（0.1 mm 单位）", unit: Some("0.1mm") },
        "isEnableUpStroke" => FieldMeta { title: "独立的上收/下击灵敏度", description: "分别设置按下触发与抬起重置灵敏度", unit: None },
        "isHyperShift" => FieldMeta { title: "HyperShift 副层", description: "按住 HyperShift 键时激活的副层配置", unit: None },
        "enable" | "enabled" | "isEnabled" => FieldMeta { title: "启用", description: "功能开关状态", unit: None },
        _ => FieldMeta { title: "", description: "", unit: None },
    }
}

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
    let q = query.trim().to_lowercase();
    let mut hits = Vec::new();
    fn visit(
        value: &Value,
        parent: &str,
        top_key: &str,
        q: &str,
        hits: &mut Vec<SearchHit>,
    ) {
        for (key, child) in entries(value) {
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
            }
            if hits.len() >= 80 {
                return;
            }
            if child.is_object() || (child.is_array() && child.as_array().is_some_and(|a| a.len() <= 20)) {
                visit(child, &pointer, root_key, q, hits);
            }
        }
    }
    visit(profile, "", "", &q, &mut hits);
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn resolves_context_sensitive_paths() {
        assert_eq!(describe("/actuationPoint/0", "0", &json!(1.2)).title, "按下触发点");
        assert_eq!(describe("/actuationPoint/1", "1", &json!(1.2)).title, "抬起重置点");
        assert_eq!(describe("/dpi/x", "x", &json!(800)).title, "X 轴灵敏度");
        assert_eq!(describe("/bottomDeadzone/value", "value", &json!("medium")).title, "开关的死区");
    }

    #[test]
    fn maps_official_deadzone_and_snap_tap_enums() {
        assert_eq!(deadzone_label("low"), "响应式");
        assert_eq!(deadzone_label("medium"), "中等");
        assert_eq!(deadzone_label("high"), "稳定");
        assert_eq!(deadzone_label("custom_unknown"), "custom_unknown");
        assert_eq!(snap_tap_mode_label("LAST_INPUT"), "最后的输入");
    }

    #[test]
    fn converts_magnetic_raw_actuation_units_accurately() {
        assert_eq!(raw_actuation_to_mm(4914.0), 0.30);
        assert_eq!(raw_actuation_to_mm(3276.0), 0.20);
        assert_eq!(raw_actuation_to_mm(13104.0), 0.80);
        assert_eq!(raw_actuation_to_mm(19656.0), 1.20);
        assert_eq!(mm_to_raw_actuation(0.30), 4914);
        assert_eq!(mm_to_raw_actuation(0.80), 13104);
    }

    #[test]
    fn cleans_key_names_and_searches_chinese_and_raw_keys() {
        assert_eq!(clean_key_name("KEY_SPACEBAR"), "SPACE");
        assert_eq!(clean_key_name("KEY_A"), "A");
        let profile = json!({
            "isEnableKeyboardKeys": true,
            "bottomDeadzone": { "value": "medium" },
            "pollingRate": 8000
        });
        let hits = search_profile(&profile, "直通");
        assert!(hits.iter().any(|h| h.pointer == "/isEnableKeyboardKeys"));
        let hits2 = search_profile(&profile, "deadzone");
        assert!(hits2.iter().any(|h| h.pointer == "/bottomDeadzone"));
    }
}
```

- [x] **Step 2: 验收命令（待 Task 10 整体装配或用户授权后运行）**

Command (user-run / authorized only): `cargo test -p synapse4-editor schema::tests`
Expected: 4 tests PASS。

---

### Task 3: 实现多设备分类、USB PID 兜底表与动态全览区块构建（`src-gpui/src/device.rs`）

**Files:**
- Create: `src-gpui/src/device.rs`

- [x] **Step 1: 创建 `src-gpui/src/device.rs` 并内含覆盖真实鼠标/键盘样本与非磁轴键盘的单元测试**

```rust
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
    KeyboardCompetitive,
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
    if profile.get("dpi").is_some()
        || profile.get("dpiStages").is_some()
        || profile.get("dynamicSensitivity").is_some()
    {
        DeviceKind::Mouse
    } else if profile.get("actuationPoint").is_some()
        || profile.get("snapTap").is_some()
        || profile.get("gamingMode").is_some()
        || profile.get("bottomDeadzone").is_some()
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
    format!(
        "Razer {} (PID 0x{:04X})",
        kind.zh_label(),
        document.product_id
    )
}

pub fn has_any_key(profile: &Value, keys: &[&str]) -> bool {
    keys.iter().any(|key| profile.get(*key).is_some())
}

pub fn has_mouse_curve(profile: &Value) -> bool {
    profile
        .get("dynamicSensitivity")
        .and_then(|v| v.get("points"))
        .is_some_and(Value::is_array)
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
    if has_any_key(profile, &["actuationPoint", "continuousRapidTrigger"]) {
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
                            m.get("rapidTrigger").is_some() || m.get("actuationPoint").is_some()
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
    "rotation",
    "selectedSensitivityMatcher",
];

pub const MOUSE_BINDING_KEYS: &[&str] = &["mappings", "sidePanelMappings", "macro"];

pub const KEYBOARD_CUSTOM_KEYS: &[&str] = &[
    "mappings",
    "gamingMode",
    "pollingRate",
    "bottomDeadzone",
    "isEnableKeyboardKeys",
    "isGamepadOverride",
];

pub const KEYBOARD_COMPETITIVE_KEYS: &[&str] = &[
    "snapTap",
    "singleKeySnapTap",
    "dualKeypressPriority",
    "interruptKey",
];

pub const LIGHTING_POWER_KEYS: &[&str] = &[
    "brightness",
    "quickEffects",
    "switchOffLighting",
    "lowPowerMode",
    "powerSavingValue",
    "indicatorLedStatus",
];

const NUMBERS: &[&str] = &["01", "02", "03", "04", "05", "06"];

/// 按设备族与实际存在的 JSON 字段动态构建全览区块，彻底消除空分类与跨设备错配。
pub fn build_sections(kind: DeviceKind, profile: &Value) -> Vec<DeckSection> {
    let mut raw: Vec<(SectionId, &'static str, &'static str)> = Vec::new();
    match kind {
        DeviceKind::Mouse => {
            if has_any_key(profile, MOUSE_SENSOR_KEYS) {
                raw.push((
                    SectionId::MouseSensor,
                    "性能与传感",
                    "DPI 档位矩阵 · 轮询率 · 传感器旋转校正",
                ));
            }
            if has_mouse_curve(profile) {
                raw.push((
                    SectionId::MouseCurve,
                    "动态灵敏度",
                    "响应曲线画布 · 250 点查找表实时重算",
                ));
            }
            let has_nonempty_bindings = MOUSE_BINDING_KEYS.iter().any(|k| {
                profile.get(*k).is_some_and(|v| match v {
                    Value::Array(a) => !a.is_empty(),
                    Value::Object(m) => !m.is_empty(),
                    _ => true,
                })
            });
            if has_nonempty_bindings {
                raw.push((
                    SectionId::MouseBindings,
                    "按键与侧键",
                    "按键映射 · 侧键与宏绑定",
                ));
            }
            if has_any_key(profile, LIGHTING_POWER_KEYS) {
                raw.push((
                    SectionId::LightingPower,
                    "电源与灯效",
                    "低电量保护 · 无线休眠 · 指示灯与灯效",
                ));
            }
            raw.push((
                SectionId::MetadataAndExtra,
                "元数据与扩展",
                "配置名称 · GUID · 其他全部保留字段",
            ));
        }
        DeviceKind::Keyboard => {
            if has_any_key(profile, KEYBOARD_CUSTOM_KEYS) {
                raw.push((
                    SectionId::KeyboardCustom,
                    "键位与自定义",
                    "键位层切换 · 游戏模式 · 轮询率 · 开关死区",
                ));
            }
            if has_keyboard_analog_trigger(profile) {
                raw.push((
                    SectionId::KeyboardTrigger,
                    "触发与 Rapid Trigger",
                    "全局触发行程 · 单键快速触发 · 连续 RT",
                ));
            }
            if has_any_key(profile, KEYBOARD_COMPETITIVE_KEYS) {
                raw.push((
                    SectionId::KeyboardCompetitive,
                    "竞技辅助",
                    "SNAP TAP · SNAP FLEX · 双键敲击优先 · 中断键",
                ));
            }
            if has_any_key(profile, LIGHTING_POWER_KEYS) {
                raw.push((
                    SectionId::LightingPower,
                    "灯光与熄灯",
                    "背光亮度 · 快速灯效配色 · 息屏与闲置熄灯",
                ));
            }
            raw.push((
                SectionId::MetadataAndExtra,
                "元数据与扩展",
                "配置名称 · GUID · 已校准键与其余字段",
            ));
        }
        DeviceKind::Audio | DeviceKind::Controller | DeviceKind::Generic => {
            raw.push((
                SectionId::GenericCore,
                "设备参数",
                "按原始结构呈现并无损编辑全部设备配置",
            ));
            if has_any_key(profile, LIGHTING_POWER_KEYS) {
                raw.push((
                    SectionId::LightingPower,
                    "灯光与电源",
                    "背光 · 快速灯效 · 休眠与电量策略",
                ));
            }
            raw.push((
                SectionId::MetadataAndExtra,
                "元数据与扩展",
                "配置名称 · GUID · 其他未知字段",
            ));
        }
    }

    raw.into_iter()
        .enumerate()
        .map(|(idx, (id, title, subtitle))| DeckSection {
            id,
            number: NUMBERS.get(idx).copied().unwrap_or("99"),
            title,
            subtitle,
        })
        .collect()
}

/// 返回顶层键归属的区块，供全局搜索定位滚动使用。
pub fn section_for_top_key(kind: DeviceKind, top_key: &str, profile: &Value) -> SectionId {
    match kind {
        DeviceKind::Mouse => {
            if top_key == "dynamicSensitivity" && has_mouse_curve(profile) {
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
            if matches!(top_key, "actuationPoint" | "continuousRapidTrigger") {
                SectionId::KeyboardTrigger
            } else if KEYBOARD_COMPETITIVE_KEYS.contains(&top_key) {
                SectionId::KeyboardCompetitive
            } else if KEYBOARD_CUSTOM_KEYS.contains(&top_key) {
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

/// 返回未在专属驱动面板中直接渲染的顶层键，统一交由 `generic_fields.rs` 无损展示。
pub fn extra_top_keys(kind: DeviceKind, profile: &Value) -> Vec<String> {
    let Some(map) = profile.as_object() else {
        return Vec::new();
    };
    map.keys()
        .filter(|key| {
            let k = key.as_str();
            if matches!(k, "name" | "guid") {
                return false;
            }
            if LIGHTING_POWER_KEYS.contains(&k) {
                return false;
            }
            match kind {
                DeviceKind::Mouse => {
                    if MOUSE_SENSOR_KEYS.contains(&k) {
                        return false;
                    }
                    if k == "dynamicSensitivity" && has_mouse_curve(profile) {
                        return false;
                    }
                    true
                }
                DeviceKind::Keyboard => {
                    if KEYBOARD_CUSTOM_KEYS.contains(&k)
                        || KEYBOARD_COMPETITIVE_KEYS.contains(&k)
                        || matches!(k, "actuationPoint" | "continuousRapidTrigger")
                    {
                        return false;
                    }
                    true
                }
                DeviceKind::Audio | DeviceKind::Controller | DeviceKind::Generic => false,
            }
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;
    use synapse4_core::codec;

    fn load_fixture(rel: &str) -> DecodedDocument {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join(rel);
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
        assert!(!sections.iter().any(|s| s.id == SectionId::KeyboardTrigger));
    }

    #[test]
    fn keyboard_fixture_excludes_mouse_curve_and_detects_magnetic_sections() {
        let doc = load_fixture("fixtures/synapse4/keyboard/Huntsman V3 HE Magnetic 8KHz.synapse4");
        let profile = &doc.profiles[0].data;
        let kind = detect_device_kind(&doc.category, profile);
        assert_eq!(kind, DeviceKind::Keyboard);
        assert!(has_keyboard_key_mappings(profile));
        assert!(has_keyboard_analog_trigger(profile));

        let sections = build_sections(kind, profile);
        assert!(!sections.iter().any(|s| s.id == SectionId::MouseCurve));
        assert!(sections.iter().any(|s| s.id == SectionId::KeyboardCustom));
        assert!(sections.iter().any(|s| s.id == SectionId::KeyboardTrigger));
        assert!(sections.iter().any(|s| s.id == SectionId::KeyboardCompetitive));
        assert!(sections.iter().any(|s| s.id == SectionId::LightingPower));
    }

    #[test]
    fn non_magnetic_keyboard_hides_trigger_and_competitive_sections() {
        let profile = json!({
            "name": "办公",
            "guid": "0000",
            "pollingRate": 1000,
            "gamingMode": { "state": 0 },
            "brightness": { "isEnabled": true, "value": 50 }
        });
        let kind = detect_device_kind("KEYBOARD", &profile);
        let sections = build_sections(kind, &profile);
        assert!(sections.iter().any(|s| s.id == SectionId::KeyboardCustom));
        assert!(!sections.iter().any(|s| s.id == SectionId::KeyboardTrigger));
        assert!(!sections.iter().any(|s| s.id == SectionId::KeyboardCompetitive));
        assert!(!sections.iter().any(|s| s.id == SectionId::MouseCurve));
    }
}
```

- [x] **Step 2: 验收命令（待 Task 10 整体装配或用户授权后运行）**

Command (user-run / authorized only): `cargo test -p synapse4-editor device::tests`
Expected: 3 tests PASS。

---

### Task 4: 搭建 Obsidian Hardware 暗黑主题与驱动级基础 UI 构件（`src-gpui/src/theme.rs`）

**Files:**
- Modify: `src-gpui/src/theme.rs`

- [x] **Step 1: 重写 `src-gpui/src/theme.rs` 完成 `gpui-component` 主题覆写与雷蛇驱动基础构件**

```rust
use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, AnyElement, App, Div, ElementId, FontWeight, Hsla,
    InteractiveElement, IntoElement, ParentElement, SharedString, Stateful, Styled, Window, div,
    ease_out_quint, prelude::FluentBuilder as _, px, rgb, rgba,
};
use gpui_component::theme::{Theme, ThemeMode, ThemeTokens};

pub const BG_CHROME: u32 = 0x0b0d10;
pub const BG_CANVAS: u32 = 0x121417;
pub const BG_PANEL: u32 = 0x16191d;
pub const BG_PANEL_HEADER: u32 = 0x1a1e23;
pub const BG_CONTROL: u32 = 0x0f1215;
pub const BG_HOVER: u32 = 0x20252c;
pub const BG_ACTIVE: u32 = 0x272d36;

pub const BORDER_SUBTLE: u32 = 0x22272f;
pub const BORDER_STRONG: u32 = 0x303742;

pub const RAZER_GREEN: u32 = 0x44d62c;
pub const RAZER_GREEN_HOVER: u32 = 0x55e23d;
pub const RAZER_GREEN_DARK: u32 = 0x0a1408;
pub const RAZER_GREEN_TINT: u32 = 0x152515;

pub const CURVE_AMBER: u32 = 0xf59e0b;
pub const INFO_BLUE: u32 = 0x60a5fa;
pub const ERROR_RED: u32 = 0xef4444;

pub const TEXT_PRIMARY: u32 = 0xedf1f5;
pub const TEXT_SECONDARY: u32 = 0x9aa4b2;
pub const TEXT_MUTED: u32 = 0x66707d;

pub fn hsla_hex(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// 覆写 `gpui-component` 全局主题为 Obsidian Hardware 暗黑硬件风格。
pub fn apply_obsidian_hardware_theme(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    let theme = Theme::global_mut(cx);

    theme.font_size = px(13.);
    theme.mono_font_family = "Cascadia Mono".into();
    theme.mono_font_size = px(12.);
    theme.radius = px(5.);
    theme.radius_lg = px(7.);
    theme.shadow = false;
    theme.sheet.margin_top = px(42.);

    let c = &mut theme.colors;
    c.background = hsla_hex(BG_CANVAS);
    c.foreground = hsla_hex(TEXT_PRIMARY);
    c.border = hsla_hex(BORDER_SUBTLE);
    c.input = hsla_hex(BORDER_STRONG);
    c.ring = hsla_hex(RAZER_GREEN);

    c.title_bar = hsla_hex(BG_CHROME);
    c.title_bar_border = hsla_hex(BORDER_SUBTLE);
    c.status_bar = hsla_hex(BG_CHROME);
    c.status_bar_border = hsla_hex(BORDER_SUBTLE);

    c.popover = hsla_hex(BG_PANEL);
    c.popover_foreground = hsla_hex(TEXT_PRIMARY);
    c.overlay = rgba(0x00000099).into();

    c.primary = hsla_hex(RAZER_GREEN);
    c.primary_hover = hsla_hex(RAZER_GREEN_HOVER);
    c.primary_active = hsla_hex(RAZER_GREEN);
    c.primary_foreground = hsla_hex(RAZER_GREEN_DARK);

    c.button = hsla_hex(BG_CONTROL);
    c.button_hover = hsla_hex(BG_HOVER);
    c.button_active = hsla_hex(BG_ACTIVE);
    c.button_foreground = hsla_hex(TEXT_PRIMARY);

    c.button_primary = hsla_hex(RAZER_GREEN);
    c.button_primary_hover = hsla_hex(RAZER_GREEN_HOVER);
    c.button_primary_active = hsla_hex(RAZER_GREEN);
    c.button_primary_foreground = hsla_hex(RAZER_GREEN_DARK);

    c.secondary = hsla_hex(BG_PANEL_HEADER);
    c.secondary_hover = hsla_hex(BG_HOVER);
    c.secondary_active = hsla_hex(BG_ACTIVE);
    c.secondary_foreground = hsla_hex(TEXT_PRIMARY);

    c.muted = hsla_hex(BG_CONTROL);
    c.muted_foreground = hsla_hex(TEXT_SECONDARY);
    c.accent = hsla_hex(BG_HOVER);
    c.accent_foreground = hsla_hex(TEXT_PRIMARY);

    c.switch = hsla_hex(0x2c333d);
    c.switch_thumb = hsla_hex(TEXT_PRIMARY);
    c.slider_bar = hsla_hex(CURVE_AMBER);
    c.slider_thumb = hsla_hex(TEXT_PRIMARY);

    c.success = hsla_hex(RAZER_GREEN);
    c.success_foreground = hsla_hex(RAZER_GREEN_DARK);
    c.warning = hsla_hex(CURVE_AMBER);
    c.warning_foreground = hsla_hex(BG_CHROME);
    c.danger = hsla_hex(ERROR_RED);
    c.danger_foreground = hsla_hex(TEXT_PRIMARY);
    c.info = hsla_hex(INFO_BLUE);
    c.info_foreground = hsla_hex(BG_CHROME);

    c.list = hsla_hex(BG_PANEL);
    c.list_hover = hsla_hex(BG_HOVER);
    c.list_active = hsla_hex(RAZER_GREEN_TINT);
    c.list_active_border = hsla_hex(RAZER_GREEN);

    c.scrollbar = rgba(0x0b0d1000).into();
    c.scrollbar_thumb = hsla_hex(0x2a313b);
    c.scrollbar_thumb_hover = hsla_hex(0x3b4553);

    c.caret = hsla_hex(RAZER_GREEN);
    c.selection = rgba(0x44d62c38).into();

    theme.tokens = ThemeTokens::from(&theme.colors);
}

/// 顶层全览区块标题条（带编号徽标，与顶部锚点栏一致）。
pub fn section_banner(number: &str, title: &str, subtitle: &str) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .pb_2()
        .mb_3()
        .border_b_1()
        .border_color(rgb(BORDER_SUBTLE))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .px(px(6.))
                        .py(px(2.))
                        .rounded(px(3.))
                        .bg(rgb(RAZER_GREEN_TINT))
                        .border_1()
                        .border_color(rgba(0x44d62c44))
                        .font_family("Cascadia Mono")
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(RAZER_GREEN))
                        .child(number.to_owned()),
                )
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(TEXT_PRIMARY))
                        .child(title.to_owned()),
                ),
        )
        .child(
            div()
                .text_size(px(11.5))
                .text_color(rgb(TEXT_MUTED))
                .child(subtitle.to_owned()),
        )
}

/// 雷云 4 驱动级沉降面板：绿字标题 + 同行内联控件（开关等）+ 可选右插槽 + 内容区。
pub fn driver_panel(
    title: impl Into<SharedString>,
    inline_after_title: Option<AnyElement>,
    right_slot: Option<AnyElement>,
    description: Option<SharedString>,
    body: AnyElement,
) -> Div {
    div()
        .flex()
        .flex_col()
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(BORDER_SUBTLE))
        .bg(rgb(BG_PANEL))
        .overflow_hidden()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .px_4()
                .py(px(10.))
                .bg(rgb(BG_PANEL_HEADER))
                .border_b_1()
                .border_color(rgb(BORDER_SUBTLE))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(RAZER_GREEN))
                                .child(title.into()),
                        )
                        .when_some(inline_after_title, |row, el| row.child(el)),
                )
                .when_some(right_slot, |row, el| row.child(el)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
                .when_some(description, |col, text| {
                    col.child(
                        div()
                            .text_size(px(11.5))
                            .text_color(rgb(TEXT_SECONDARY))
                            .child(text),
                    )
                })
                .child(body),
        )
}

/// 单行细线检查器行（彻底取代散装白底圆角卡片）。
pub fn inspector_row(
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    raw_key: Option<SharedString>,
    highlighted: bool,
    control: AnyElement,
) -> Div {
    let subtitle: SharedString = subtitle.into();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .py(px(9.))
        .px(px(4.))
        .rounded(px(4.))
        .border_b_1()
        .border_color(rgb(if highlighted { RAZER_GREEN } else { BORDER_SUBTLE }))
        .when(highlighted, |row| row.bg(rgb(RAZER_GREEN_TINT)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(TEXT_PRIMARY))
                                .child(title.into()),
                        )
                        .when_some(raw_key, |row, key| {
                            row.child(
                                div()
                                    .font_family("Cascadia Mono")
                                    .text_size(px(10.))
                                    .text_color(rgb(TEXT_MUTED))
                                    .child(key),
                            )
                        }),
                )
                .when(!subtitle.is_empty(), |col| {
                    col.child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(TEXT_SECONDARY))
                            .child(subtitle),
                    )
                }),
        )
        .child(div().flex_none().child(control))
}

/// 单行等宽轮询率方格按钮（雷云 4 驱动样式：激活为 1px 雷蛇绿描边 + 暗绿底）。
pub fn polling_box(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .h(px(30.))
        .px_2()
        .rounded(px(4.))
        .border_1()
        .border_color(rgb(if active { RAZER_GREEN } else { BORDER_STRONG }))
        .bg(rgb(if active { RAZER_GREEN_TINT } else { BG_CONTROL }))
        .font_family("Cascadia Mono")
        .text_size(px(11.5))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(rgb(if active { RAZER_GREEN } else { TEXT_SECONDARY }))
        .cursor_pointer()
        .hover(|s| {
            s.bg(rgb(if active { RAZER_GREEN_TINT } else { BG_HOVER }))
                .text_color(rgb(TEXT_PRIMARY))
        })
        .child(label.into())
}

/// 实心雷蛇绿胶囊分段按钮项（用于 `[ 标准 | Hypershift ]`、`[ 响应式 | 中等 | 稳定 ]`、曲线模式）。
pub fn pill_item(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(px(26.))
        .px_3()
        .rounded_full()
        .bg(rgb(if active { RAZER_GREEN } else { BG_CONTROL }))
        .text_size(px(11.5))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(rgb(if active {
            RAZER_GREEN_DARK
        } else {
            TEXT_SECONDARY
        }))
        .cursor_pointer()
        .hover(|s| {
            if active {
                s.bg(rgb(RAZER_GREEN_HOVER))
            } else {
                s.bg(rgb(BG_HOVER)).text_color(rgb(TEXT_PRIMARY))
            }
        })
        .child(label.into())
}

/// 胶囊外槽容器。
pub fn pill_track() -> Div {
    div()
        .inline_flex()
        .items_center()
        .gap(px(2.))
        .p(px(2.))
        .rounded_full()
        .border_1()
        .border_color(rgb(BORDER_STRONG))
        .bg(rgb(BG_CONTROL))
}

/// 键帽徽标（用于 Snap Tap / 双键敲击优先 / 游戏模式快捷键）。
pub fn keycap_badge(text: impl Into<SharedString>, active: bool) -> Div {
    div()
        .inline_flex()
        .items_center()
        .justify_center()
        .min_w(px(30.))
        .h(px(26.))
        .px_2()
        .rounded(px(4.))
        .border_1()
        .border_b_2()
        .border_color(rgb(if active { RAZER_GREEN } else { BORDER_STRONG }))
        .bg(rgb(if active { RAZER_GREEN_TINT } else { BG_CONTROL }))
        .font_family("Cascadia Mono")
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(if active { RAZER_GREEN } else { TEXT_PRIMARY }))
        .child(text.into())
}

/// 面板出现微淡入动效（160ms ease_out_quint，自动遵循系统 Reduce Motion）。
pub fn animate_panel_enter(id: impl Into<ElementId>, panel: Div) -> impl IntoElement {
    panel.with_animation(
        id,
        Animation::new(Duration::from_millis(160)).with_easing(ease_out_quint()),
        |el, delta| el.opacity(0.65 + 0.35 * delta),
    )
}

/// 步进数值外框（左减、中值可点击进入内联编辑、右加）。
pub fn stepper_shell(
    dec_btn: AnyElement,
    center: AnyElement,
    inc_btn: AnyElement,
) -> Div {
    div()
        .inline_flex()
        .items_center()
        .h(px(28.))
        .rounded(px(4.))
        .border_1()
        .border_color(rgb(BORDER_STRONG))
        .bg(rgb(BG_CONTROL))
        .overflow_hidden()
        .child(dec_btn)
        .child(center)
        .child(inc_btn)
}

pub fn stepper_button(id: impl Into<ElementId>, glyph: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(26.))
        .h_full()
        .bg(rgb(BG_PANEL_HEADER))
        .text_size(px(13.))
        .text_color(rgb(TEXT_SECONDARY))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(BG_HOVER)).text_color(rgb(TEXT_PRIMARY)))
        .active(|s| s.bg(rgb(BG_ACTIVE)))
        .child(glyph)
}

pub fn format_hsla_hex(color: Hsla) -> String {
    let rgba = color.to_rgb();
    let r = (rgba.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (rgba.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (rgba.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn parse_hex_color(raw: &str) -> Option<Hsla> {
    let hex = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    if hex.len() != 6 {
        return None;
    }
    let val = u32::from_str_radix(hex, 16).ok()?;
    Some(hsla_hex(val))
}
```

---

### Task 5: 升级示波器风格动态灵敏度曲线画布与单元测试（`src-gpui/src/chart.rs`）

**Files:**
- Modify: `src-gpui/src/chart.rs`

- [x] **Step 1: 升级 `src-gpui/src/chart.rs` 支持暗黑示波器网格、1.0× 基准线、曲线下方渐层、悬浮十字线与高对比点位，并保留核心算法单测**

```rust
use gpui::{Bounds, PathBuilder, Pixels, Point, Window, fill, point, px, rgb, rgba, size};
use serde_json::{Value, json};
use synapse4_core::{
    CurvePoint,
    spline::{self, MonotoneCubicSpline},
};

use crate::theme;

pub const MODE_CUSTOM: u64 = 3;
pub const CURVE_PATH: &str = "/dynamicSensitivity";

#[derive(Clone, Copy)]
pub struct Plot {
    pub bounds: Bounds<Pixels>,
    pub x_max: f64,
    pub y_max: f64,
}

impl Plot {
    pub fn new(area: Bounds<Pixels>, x_max: f64, y_max: f64) -> Self {
        Self {
            bounds: Bounds::new(
                area.origin + point(px(46.), px(16.)),
                size(
                    (area.size.width - px(64.)).max(px(60.)),
                    (area.size.height - px(44.)).max(px(60.)),
                ),
            ),
            x_max,
            y_max,
        }
    }

    pub fn screen(self, sample: CurvePoint) -> Point<Pixels> {
        self.bounds.origin
            + point(
                self.bounds.size.width * (sample.x / self.x_max) as f32,
                self.bounds.size.height * (1. - sample.y / self.y_max) as f32,
            )
    }

    pub fn sample(self, cursor: Point<Pixels>) -> CurvePoint {
        let offset = cursor - self.bounds.origin;
        CurvePoint {
            x: f64::from(offset.x / self.bounds.size.width) * self.x_max,
            y: (1. - f64::from(offset.y / self.bounds.size.height)) * self.y_max,
        }
    }

    pub fn hit(self, points: &[CurvePoint], cursor: Point<Pixels>) -> Option<usize> {
        points
            .iter()
            .enumerate()
            .filter_map(|(index, &sample)| {
                let offset = self.screen(sample) - cursor;
                let x = f32::from(offset.x);
                let y = f32::from(offset.y);
                let distance = x * x + y * y;
                (distance <= 144.).then_some((index, distance))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }
}

pub fn mode(value: &Value) -> u64 {
    value["mode"].as_u64().unwrap_or(MODE_CUSTOM)
}

pub fn items(value: &Value) -> Vec<Value> {
    value["points"].as_array().cloned().unwrap_or_default()
}

pub fn points(value: &Value) -> Vec<CurvePoint> {
    if let Some(preset) = spline::official_presets()
        .into_iter()
        .find(|preset| u64::from(preset.mode) == mode(value))
    {
        return preset.points;
    }
    items(value)
        .iter()
        .map(decode)
        .collect::<Result<_, _>>()
        .unwrap_or_default()
}

fn decode(value: &Value) -> Result<CurvePoint, String> {
    serde_json::from_value(value.clone()).map_err(|_| "控制点坐标无效，请检查原始 JSON".into())
}

pub fn extents(points: &[CurvePoint], reference: &[CurvePoint]) -> (f64, f64) {
    let (x, y) = points
        .iter()
        .chain(reference)
        .fold((55_f64, 1.4_f64), |(x, y), p| (x.max(p.x), y.max(p.y)));
    (((x + 5.) / 15.).ceil() * 15., ((y + 0.1) * 2.).ceil() / 2.)
}

pub fn moved(points: &[CurvePoint], index: usize, point: CurvePoint) -> Option<CurvePoint> {
    let old = *points.get(index)?;
    let left = if index == 0 {
        0.
    } else {
        (points[index - 1].x * 100.).floor() / 100. + 0.01
    };
    let right = points
        .get(index + 1)
        .map_or(350., |p| (p.x * 100.).ceil() / 100. - 0.01);
    let x = if index == 0 || left > right || spline::round2(point.x) == spline::round2(old.x) {
        old.x
    } else {
        spline::round2(spline::round2(point.x).clamp(left, right))
    };
    let y = if spline::round2(point.y) == spline::round2(old.y) {
        old.y
    } else {
        spline::round2(point.y).clamp(0.1, 5.)
    };
    Some(CurvePoint { x, y })
}

pub fn recompile(value: &Value, items: Vec<Value>) -> Result<Value, String> {
    let points = items.iter().map(decode).collect::<Result<Vec<_>, _>>()?;
    let lut = spline::compute_lut_250(&points).map_err(|error| error.to_string())?;
    let mut curve = value.clone();
    curve["points"] = Value::Array(items);
    curve["customSensorAccelerations"] = json!(lut);
    curve["mode"] = json!(MODE_CUSTOM);
    Ok(curve)
}

pub fn normalize(value: &Value) -> Result<Value, String> {
    let mut items = items(value);
    if items.len() > 35_001 {
        return Err("控制点数量超出支持范围".into());
    }
    let mut pairs = items
        .drain(..)
        .map(|item| decode(&item).map(|point| (point, item)))
        .collect::<Result<Vec<_>, _>>()?;
    pairs.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
    let points = pairs.iter().map(|(point, _)| *point).collect::<Vec<_>>();
    let adjusted = spline::normalize_points_2dp(&points);
    let items = pairs
        .into_iter()
        .zip(adjusted)
        .map(|((_, mut item), point)| {
            item["x"] = json!(point.x);
            item["y"] = json!(point.y);
            item
        })
        .collect();
    recompile(value, items)
}

pub fn paint(
    plot: Plot,
    points: &[CurvePoint],
    reference: &[CurvePoint],
    selected: Option<usize>,
    hover: Option<usize>,
    window: &mut Window,
) {
    let area = plot.bounds;

    // 垂直网格线（6 等分）
    for i in 0..=6 {
        let x = area.left() + area.size.width * (i as f32 / 6.);
        window.paint_quad(fill(
            Bounds::new(point(x, area.top()), size(px(1.), area.size.height)),
            rgb(if i == 0 { 0x2a313b } else { 0x1a1f26 }),
        ));
    }
    // 水平网格线（4 等分）
    for i in 0..=4 {
        let y = area.top() + area.size.height * (i as f32 / 4.);
        window.paint_quad(fill(
            Bounds::new(point(area.left(), y), size(area.size.width, px(1.))),
            rgb(if i == 4 { 0x2a313b } else { 0x1a1f26 }),
        ));
    }

    // 1.0× 基准参考线（高亮暗灰标尺）
    if plot.y_max >= 1.0 {
        let y1 = plot.screen(CurvePoint { x: 0., y: 1.0 }).y;
        window.paint_quad(fill(
            Bounds::new(point(area.left(), y1), size(area.size.width, px(1.))),
            rgba(0x44d62c38),
        ));
    }

    // 悬停/选中控制点十字引导线
    if let Some(idx) = hover.or(selected)
        && let Some(&pt) = points.get(idx)
    {
        let center = plot.screen(pt);
        window.paint_quad(fill(
            Bounds::new(point(center.x, area.top()), size(px(1.), area.size.height)),
            rgba(0x44d62c55),
        ));
        window.paint_quad(fill(
            Bounds::new(point(area.left(), center.y), size(area.size.width, px(1.))),
            rgba(0x44d62c55),
        ));
    }

    // 主曲线下方半透明琥珀面积填充
    if let Ok(spline) = MonotoneCubicSpline::new(points) {
        let mut fill_path = PathBuilder::fill();
        let bottom_y = area.bottom();
        for i in 0..=120 {
            let x = plot.x_max * f64::from(i) / 120.;
            let p = plot.screen(CurvePoint {
                x,
                y: spline.eval(x),
            });
            if i == 0 {
                fill_path.move_to(point(p.x, bottom_y));
                fill_path.line_to(p);
            } else {
                fill_path.line_to(p);
            }
        }
        fill_path.line_to(point(area.right(), bottom_y));
        fill_path.close();
        if let Ok(built) = fill_path.build() {
            window.paint_path(built, rgba(0xf59e0b1c));
        }
    }

    // 参考曲线与主曲线描边
    for (data, color, width) in [
        (reference, 0x64748b, 1.5),
        (points, theme::CURVE_AMBER, 2.4),
    ] {
        if let Ok(spline) = MonotoneCubicSpline::new(data) {
            let mut path = PathBuilder::stroke(px(width));
            for i in 0..=200 {
                let x = plot.x_max * f64::from(i) / 200.;
                let p = plot.screen(CurvePoint {
                    x,
                    y: spline.eval(x),
                });
                if i == 0 {
                    path.move_to(p);
                } else {
                    path.line_to(p);
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(color));
            }
        }
    }

    // 控制点渲染（选中/悬浮带雷蛇绿外环光晕）
    for (index, &sample) in points.iter().enumerate() {
        let center = plot.screen(sample);
        let highlighted = selected == Some(index) || hover == Some(index);
        if highlighted {
            let halo = px(11.);
            window.paint_quad(
                fill(
                    Bounds::new(center - point(halo, halo), size(halo * 2., halo * 2.)),
                    rgba(0x44d62c30),
                )
                .corner_radii(halo),
            );
        }
        let radius = if highlighted { px(6.5) } else { px(4.5) };
        window.paint_quad(
            fill(
                Bounds::new(center - point(radius, radius), size(radius * 2., radius * 2.)),
                rgb(if highlighted {
                    theme::RAZER_GREEN
                } else {
                    theme::CURVE_AMBER
                }),
            )
            .corner_radii(radius),
        );
        let inner = radius - px(2.);
        window.paint_quad(
            fill(
                Bounds::new(center - point(inner, inner), size(inner * 2., inner * 2.)),
                rgb(theme::BG_CHROME),
            )
            .corner_radii(inner),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moved_keeps_monotonic_x_and_clamps_origin_x() {
        let pts = vec![
            CurvePoint { x: 0.0, y: 1.0 },
            CurvePoint { x: 20.0, y: 1.2 },
            CurvePoint { x: 80.0, y: 1.5 },
        ];
        let origin = moved(&pts, 0, CurvePoint { x: 10.0, y: 1.1 }).unwrap();
        assert_eq!(origin.x, 0.0);
        assert_eq!(origin.y, 1.1);

        let mid = moved(&pts, 1, CurvePoint { x: 99.0, y: 1.3 }).unwrap();
        assert!(mid.x < 80.0);
        assert_eq!(mid.y, 1.3);
    }

    #[test]
    fn recompile_generates_250_lut_entries() {
        let base = json!({
            "state": 1,
            "mode": 3,
            "points": [],
            "customSensorAccelerations": []
        });
        let updated = recompile(
            &base,
            vec![json!({"x": 0.0, "y": 1.0}), json!({"x": 100.0, "y": 1.6})],
        )
        .unwrap();
        assert_eq!(updated["customSensorAccelerations"].as_array().unwrap().len(), 250);
        assert_eq!(updated["mode"], MODE_CUSTOM);
    }
}
```

- [x] **Step 2: 验收命令（待 Task 10 整体装配或用户授权后运行）**

Command (user-run / authorized only): `cargo test -p synapse4-editor chart::tests`
Expected: 2 tests PASS。

---

### Task 6: 构建顶栏控制台、粘性锚点导航、待机拖放台与右侧抽屉体系

**Files:**
- Create: `src-gpui/src/panels/mod.rs`
- Create: `src-gpui/src/panels/chrome.rs`
- Create: `src-gpui/src/panels/empty.rs`
- Create: `src-gpui/src/panels/drawers.rs`

- [x] **Step 1: 创建 `src-gpui/src/panels/mod.rs`**

```rust
pub mod chrome;
pub mod drawers;
pub mod empty;
pub mod generic_fields;
pub mod keyboard_competitive;
pub mod keyboard_magnetic;
pub mod keyboard_visual;
pub mod lighting_power;
pub mod mouse_curve;
pub mod mouse_sensor;
```

- [x] **Step 2: 创建 `src-gpui/src/panels/chrome.rs`（42px `TitleBar` + 36px 粘性锚点栏 + 28px 硬件状态栏）**

```rust
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled,
    Window, WindowControlArea, div, img, prelude::FluentBuilder as _, px, rgb, rgba,
};
use gpui_component::{
    Disableable as _, IconName, Sizable as _, TitleBar,
    button::{Button, ButtonVariants as _},
};

use crate::{
    device::{self, DeckSection, DeviceKind},
    document::profile_name,
    editor::Editor,
    panels::drawers,
    theme,
};

pub fn render_titlebar(editor: &mut Editor, _window: &mut Window, cx: &mut Context<Editor>) -> AnyElement {
    let has_doc = editor.document.is_some();
    let dirty = editor.dirty();
    let kind = editor.device_kind();
    let can_undo = editor.document.as_ref().is_some_and(|d| d.can_undo());
    let can_redo = editor.document.as_ref().is_some_and(|d| d.can_redo());
    let undo_len = editor.document.as_ref().map_or(0, |d| d.undo_len());
    let hash_valid = editor
        .document
        .as_ref()
        .and_then(|d| d.profile())
        .is_some_and(|p| p.hash_valid);

    let device_title = editor.document.as_ref().map_or_else(
        || "Synapse 4 配置编辑器".to_owned(),
        |doc| device::resolve_device_name(&doc.current, kind),
    );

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
            row.child(
                div()
                    .px(px(6.))
                    .py(px(1.))
                    .rounded(px(3.))
                    .bg(rgba(0xf59e0b22))
                    .border_1()
                    .border_color(rgba(0xf59e0b55))
                    .text_size(px(10.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(theme::CURVE_AMBER))
                    .child("未保存"),
            )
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
                    .bg(rgb(if active { theme::BG_ACTIVE } else { theme::BG_CONTROL }))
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
                .tooltip("打开配置 (Ctrl+O)")
                .on_click(cx.listener(|this, _, window, cx| this.open_picker(window, cx))),
        )
        .child(
            Button::new("tb-undo")
                .icon(IconName::Undo2)
                .xsmall()
                .ghost()
                .disabled(!can_undo)
                .tooltip(format!("撤销 (Ctrl+Z · {undo_len} 步)"))
                .on_click(cx.listener(|this, _, window, cx| this.history(false, window, cx))),
        )
        .child(
            Button::new("tb-redo")
                .icon(IconName::Redo2)
                .xsmall()
                .ghost()
                .disabled(!can_redo)
                .tooltip("重做 (Ctrl+Y)")
                .on_click(cx.listener(|this, _, window, cx| this.history(true, window, cx))),
        )
        .child(
            Button::new("tb-find")
                .icon(IconName::Search)
                .xsmall()
                .ghost()
                .disabled(!has_doc)
                .tooltip("全局查找配置项 (Ctrl+K)")
                .on_click(cx.listener(|this, _, window, cx| {
                    drawers::open_search_sheet(this, window, cx);
                })),
        )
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
                    .child(if hash_valid { "MD5 ✓" } else { "MD5 待更新" }),
            )
        })
        .child(
            Button::new("tb-export")
                .label("导出")
                .xsmall()
                .ghost()
                .disabled(!has_doc)
                .tooltip("导出副本 (Ctrl+Shift+S)")
                .on_click(cx.listener(|this, _, window, cx| this.save(true, window, cx))),
        )
        .child({
            let save = Button::new("tb-save")
                .label("保存")
                .xsmall()
                .disabled(!has_doc)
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

pub fn render_anchor_bar(
    editor: &mut Editor,
    sections: &[DeckSection],
    cx: &mut Context<Editor>,
) -> AnyElement {
    let active = editor.active_section;
    let items = sections
        .iter()
        .enumerate()
        .map(|(idx, section)| {
            let is_active = section.id == active;
            let sec_id = section.id;
            div()
                .id(format!("anchor-{idx}"))
                .relative()
                .flex()
                .items_center()
                .gap(px(6.))
                .h_full()
                .px_3()
                .cursor_pointer()
                .text_size(px(12.))
                .font_weight(if is_active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(rgb(if is_active {
                    theme::TEXT_PRIMARY
                } else {
                    theme::TEXT_SECONDARY
                }))
                .hover(|s| s.text_color(rgb(theme::TEXT_PRIMARY)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.jump_to_section(idx, sec_id, window, cx);
                }))
                .child(
                    div()
                        .font_family("Cascadia Mono")
                        .text_size(px(10.5))
                        .text_color(rgb(if is_active {
                            theme::RAZER_GREEN
                        } else {
                            theme::TEXT_MUTED
                        }))
                        .child(section.number),
                )
                .child(section.title)
                .when(is_active, |tab| {
                    tab.child(
                        div()
                            .absolute()
                            .left_2()
                            .right_2()
                            .bottom_0()
                            .h(px(2.))
                            .rounded_t(px(2.))
                            .bg(rgb(theme::RAZER_GREEN)),
                    )
                })
        })
        .collect::<Vec<_>>();

    div()
        .flex()
        .items_center()
        .justify_between()
        .w_full()
        .h(px(36.))
        .px_4()
        .bg(rgb(theme::BG_PANEL))
        .border_b_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .flex_none()
        .child(div().flex().items_center().h_full().gap_1().children(items))
        .child(
            div()
                .font_family("Cascadia Mono")
                .text_size(px(10.5))
                .text_color(rgb(theme::TEXT_MUTED))
                .child("全览模式 · Ctrl+K 快速检索"),
        )
        .into_any_element()
}

pub fn render_status_bar(editor: &Editor) -> AnyElement {
    let left_text = editor.document.as_ref().map_or_else(
        || "未打开配置 · 支持拖放 .synapse4 / .json 文件".to_owned(),
        |doc| {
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
        },
    );
    let right_text = if editor.document.is_none() {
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
```

- [x] **Step 3: 创建 `src-gpui/src/panels/empty.rs`（暗黑硬件待机拖放台）**

```rust
use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, div, img, px, rgb, rgba,
};
use gpui_component::{
    IconName, Sizable as _,
    button::{Button, ButtonVariants as _},
};

use crate::{editor::Editor, theme};

pub fn render_empty_state(cx: &mut Context<Editor>) -> AnyElement {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .p_8()
        .bg(rgb(theme::BG_CANVAS))
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_4()
                .w(px(520.))
                .p_8()
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(theme::BORDER_STRONG))
                .bg(rgb(theme::BG_PANEL))
                .child(img("app-icon.ico").size(px(52.)))
                .child(
                    div()
                        .text_size(px(18.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_PRIMARY))
                        .child("Synapse 4 原生配置工作台"),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(rgb(theme::TEXT_SECONDARY))
                        .child("拖入 .synapse4 / .json 配置文件，或点击下方按钮打开。"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .mt_1()
                        .child(cap_pill("鼠标 · DPI 与动态灵敏度曲线"))
                        .child(cap_pill("键盘 · 磁轴触发 / RT / Snap Tap"))
                        .child(cap_pill("无损保留 · 自动 MD5")),
                )
                .child(
                    div().mt_3().child(
                        Button::new("empty-open-btn")
                            .primary()
                            .icon(IconName::FolderOpen)
                            .label("打开配置文件 (Ctrl+O)")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_picker(window, cx);
                            })),
                    ),
                ),
        )
        .into_any_element()
}

fn cap_pill(text: &'static str) -> impl IntoElement {
    div()
        .px(px(8.))
        .py(px(3.))
        .rounded(px(4.))
        .bg(rgb(theme::BG_CONTROL))
        .border_1()
        .border_color(rgba(0x303742aa))
        .font_family("Cascadia Mono")
        .text_size(px(10.5))
        .text_color(rgb(theme::TEXT_SECONDARY))
        .child(text)
}
```

- [x] **Step 4: 创建 `src-gpui/src/panels/drawers.rs`（MD5 / LUT / 搜索 / JSON 右抽屉 + 未保存确认对话框 + Toast）**

```rust
use gpui::{
    ClipboardItem, Context, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Render, SharedString, Styled, Subscription, WeakEntity, Window, div, prelude::FluentBuilder as _,
    px, rgb, rgba,
};
use gpui_component::{
    IconName, Sizable as _, WindowExt as _,
    button::{Button, ButtonVariants as _},
    input::{Input, InputEvent, InputState},
    notification::NotificationType,
    scroll::ScrollableElement as _,
};
use serde_json::Value;

use crate::{
    editor::{Editor, ReplaceAction},
    schema, theme,
};

pub fn push_toast(
    kind: NotificationType,
    message: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut gpui::App,
) {
    window.push_notification((kind, message.into()), cx);
}

pub fn open_hash_sheet(editor: &mut Editor, window: &mut Window, cx: &mut Context<Editor>) {
    let Some(profile) = editor.document.as_ref().and_then(|d| d.profile()) else {
        return;
    };
    let valid = profile.hash_valid;
    let original = profile.original_hash.clone();
    let computed = profile.computed_hash.clone();

    window.open_sheet(cx, move |sheet, _, _| {
        let orig_copy = original.clone();
        let comp_copy = computed.clone();
        sheet
            .size(px(420.))
            .title(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::RAZER_GREEN))
                    .child("PROFILE MD5 签名校验"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(hash_box("文件中原始签名", original.clone(), move |_, window, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(orig_copy.clone()));
                        push_toast(NotificationType::Info, "已复制原始 MD5", window, cx);
                    }))
                    .child(hash_box("当前实时重算签名", computed.clone(), move |_, window, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(comp_copy.clone()));
                        push_toast(NotificationType::Info, "已复制当前 MD5", window, cx);
                    }))
                    .child(
                        div()
                            .p_3()
                            .rounded(px(5.))
                            .border_1()
                            .border_color(rgba(if valid { 0x44d62c55 } else { 0xf59e0b55 }))
                            .bg(rgb(if valid {
                                theme::RAZER_GREEN_TINT
                            } else {
                                theme::BG_CONTROL
                            }))
                            .text_size(px(12.))
                            .text_color(rgb(if valid {
                                theme::RAZER_GREEN
                            } else {
                                theme::CURVE_AMBER
                            }))
                            .child(if valid {
                                "签名校验一致：当前配置可直接导入官方 Razer Synapse 4。"
                            } else {
                                "配置已发生变更：执行保存或导出时会自动按递归键序规范化重算 MD5。"
                            }),
                    ),
            )
    });
}

fn hash_box(
    label: &'static str,
    value: String,
    on_copy: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded(px(5.))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .bg(rgb(theme::BG_CONTROL))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(theme::TEXT_SECONDARY))
                        .child(label),
                )
                .child(
                    Button::new(format!("copy-{label}"))
                        .icon(IconName::Copy)
                        .label("复制")
                        .xsmall()
                        .ghost()
                        .on_click(on_copy),
                ),
        )
        .child(
            div()
                .font_family("Cascadia Mono")
                .text_size(px(11.5))
                .text_color(rgb(theme::TEXT_PRIMARY))
                .child(value),
        )
}

pub fn open_lut_sheet(editor: &mut Editor, window: &mut Window, cx: &mut Context<Editor>) {
    let samples = editor
        .curve()
        .and_then(|c| c.get("customSensorAccelerations"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    window.open_sheet(cx, move |sheet, _, _| {
        let rows = samples
            .iter()
            .enumerate()
            .map(|(idx, val)| {
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(26.))
                    .px_3()
                    .border_b_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .font_family("Cascadia Mono")
                    .text_size(px(11.))
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(format!("#{:03}", idx + 1)),
                    )
                    .child(
                        div()
                            .text_color(rgb(theme::TEXT_PRIMARY))
                            .child(val.as_f64().map_or_else(
                                || val.to_string(),
                                |n| format!("{n:.10}"),
                            )),
                    )
            })
            .collect::<Vec<_>>();

        sheet
            .size(px(400.))
            .title(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme::RAZER_GREEN))
                            .child("250 点硬件采样表 (LUT)"),
                    )
                    .child(
                        div()
                            .font_family("Cascadia Mono")
                            .text_size(px(11.))
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(format!("{} 点", samples.len())),
                    ),
            )
            .child(
                div()
                    .id("lut-sheet-list")
                    .flex()
                    .flex_col()
                    .h(px(520.))
                    .rounded(px(5.))
                    .border_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .bg(rgb(theme::BG_CONTROL))
                    .overflow_y_scrollbar()
                    .children(rows),
            )
    });
}

struct SearchSheetView {
    editor: WeakEntity<Editor>,
    profile: Value,
    input: Entity<InputState>,
    _sub: Subscription,
}

impl SearchSheetView {
    fn new(editor: WeakEntity<Editor>, profile: Value, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("搜索中文名称、说明或 JSON 键（如 死区 / dpi / snapTap）...")
        });
        input.update(cx, |s, cx| s.focus(window, cx));
        let sub = cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::Change => cx.notify(),
            InputEvent::PressEnter { .. } => {
                let query = this.input.read(cx).value().to_string();
                if let Some(first) = schema::search_profile(&this.profile, &query).into_iter().next() {
                    let _ = this.editor.update(cx, |ed, cx| {
                        ed.jump_to_pointer(&first.top_key, first.pointer, window, cx);
                    });
                    window.close_sheet(cx);
                }
            }
            _ => {}
        });
        Self {
            editor,
            profile,
            input,
            _sub: sub,
        }
    }
}

impl Render for SearchSheetView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.input.read(cx).value().to_string();
        let hits = schema::search_profile(&self.profile, &query);
        let rows = hits
            .into_iter()
            .enumerate()
            .map(|(idx, hit)| {
                let editor = self.editor.clone();
                let top_key = hit.top_key.clone();
                let pointer = hit.pointer.clone();
                div()
                    .id(format!("search-hit-{idx}"))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .px_3()
                    .py_2()
                    .border_b_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(theme::BG_HOVER)))
                    .on_click(move |_, window, cx| {
                        let _ = editor.update(cx, |ed, cx| {
                            ed.jump_to_pointer(&top_key, pointer.clone(), window, cx);
                        });
                        window.close_sheet(cx);
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme::TEXT_PRIMARY))
                                    .child(hit.title),
                            )
                            .child(
                                div()
                                    .font_family("Cascadia Mono")
                                    .text_size(px(11.))
                                    .text_color(rgb(theme::RAZER_GREEN))
                                    .child(hit.preview),
                            ),
                    )
                    .child(
                        div()
                            .font_family("Cascadia Mono")
                            .text_size(px(10.))
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(hit.pointer),
                    )
            })
            .collect::<Vec<_>>();

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Input::new(&self.input).small())
            .child(
                div()
                    .id("search-results-list")
                    .flex()
                    .flex_col()
                    .h(px(480.))
                    .rounded(px(5.))
                    .border_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .bg(rgb(theme::BG_CONTROL))
                    .overflow_y_scrollbar()
                    .when(rows.is_empty(), |box_el| {
                        box_el.child(
                            div()
                                .p_4()
                                .text_size(px(12.))
                                .text_color(rgb(theme::TEXT_MUTED))
                                .child("没有匹配的配置字段"),
                        )
                    })
                    .children(rows),
            )
    }
}

pub fn open_search_sheet(editor: &mut Editor, window: &mut Window, cx: &mut Context<Editor>) {
    let Some(profile) = editor.profile().cloned() else {
        return;
    };
    let weak = cx.entity().downgrade();
    let view = cx.new(|cx| SearchSheetView::new(weak, profile, window, cx));
    window.open_sheet(cx, move |sheet, _, _| {
        sheet
            .size(px(460.))
            .title(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::RAZER_GREEN))
                    .child("快速检索配置项 (Ctrl+K)"),
            )
            .child(view.clone())
    });
}

struct JsonSheetView {
    editor: WeakEntity<Editor>,
    pointer: String,
    input: Entity<InputState>,
    error: Option<String>,
}

impl JsonSheetView {
    fn new(
        editor: WeakEntity<Editor>,
        pointer: String,
        initial: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .default_value(initial)
        });
        Self {
            editor,
            pointer,
            input,
            error: None,
        }
    }

    fn apply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw = self.input.read(cx).value().to_string();
        match serde_json::from_str::<Value>(&raw) {
            Ok(parsed) => {
                let ptr = self.pointer.clone();
                let _ = self.editor.update(cx, |ed, cx| {
                    ed.apply(&ptr, parsed, window, cx);
                });
                window.close_sheet(cx);
            }
            Err(err) => {
                self.error = Some(format!("JSON 格式错误：{err}"));
                cx.notify();
            }
        }
    }
}

impl Render for JsonSheetView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .font_family("Cascadia Mono")
                    .text_size(px(11.))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(self.pointer.clone()),
            )
            .child(Input::new(&self.input).h(px(360.)))
            .when_some(self.error.clone(), |col, msg| {
                col.child(
                    div()
                        .text_size(px(11.5))
                        .text_color(rgb(theme::ERROR_RED))
                        .child(msg),
                )
            })
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        Button::new("json-cancel")
                            .label("取消")
                            .small()
                            .ghost()
                            .on_click(|_, window, cx| window.close_sheet(cx)),
                    )
                    .child(
                        Button::new("json-apply")
                            .label("应用 JSON")
                            .small()
                            .primary()
                            .on_click(cx.listener(|this, _, window, cx| this.apply(window, cx))),
                    ),
            )
    }
}

pub fn open_json_editor_sheet(
    editor: &mut Editor,
    title: String,
    pointer: String,
    value: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) {
    let pretty = serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string());
    let weak = cx.entity().downgrade();
    let view = cx.new(|cx| JsonSheetView::new(weak, pointer, pretty, window, cx));
    window.open_sheet(cx, move |sheet, _, _| {
        sheet
            .size(px(480.))
            .title(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::RAZER_GREEN))
                    .child(format!("高级 JSON 编辑 · {title}")),
            )
            .child(view.clone())
    });
}

pub fn open_unsaved_dialog(
    editor: WeakEntity<Editor>,
    replace: ReplaceAction,
    window: &mut Window,
    cx: &mut gpui::App,
) {
    let action_desc = match replace {
        ReplaceAction::Open(_) => "打开另一个配置文件",
        ReplaceAction::Close => "退出编辑器",
    };
    let ed_discard = editor.clone();
    let ed_save = editor;
    let rep_discard = replace.clone();
    let rep_save = replace;

    window.open_dialog(cx, move |dialog, _, _| {
        let ed_d = ed_discard.clone();
        let ed_s = ed_save.clone();
        let r_d = rep_discard.clone();
        let r_s = rep_save.clone();
        dialog
            .w(px(430.))
            .overlay_closable(false)
            .title("保存未提交的更改？")
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(rgb(theme::TEXT_SECONDARY))
                    .child(format!("当前配置存在尚未保存的修改。继续将{action_desc}。")),
            )
            .footer(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .w_full()
                    .child(
                        Button::new("dlg-cancel")
                            .label("取消")
                            .small()
                            .ghost()
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("dlg-discard")
                            .label("放弃更改")
                            .small()
                            .danger()
                            .on_click(move |_, window, cx| {
                                window.close_dialog(cx);
                                let _ = ed_d.update(cx, |ed, cx| {
                                    ed.execute_replace(r_d.clone(), false, window, cx);
                                });
                            }),
                    )
                    .child(
                        Button::new("dlg-save")
                            .label("保存并继续")
                            .small()
                            .primary()
                            .on_click(move |_, window, cx| {
                                window.close_dialog(cx);
                                let _ = ed_s.update(cx, |ed, cx| {
                                    ed.execute_replace(r_s.clone(), true, window, cx);
                                });
                            }),
                    ),
            )
    });
}
```

---

### Task 7: 实现鼠标专属全览面板（`mouse_sensor.rs` 与 `mouse_curve.rs`）

**Files:**
- Create: `src-gpui/src/panels/mouse_sensor.rs`
- Create: `src-gpui/src/panels/mouse_curve.rs`

- [x] **Step 1: 创建 `src-gpui/src/panels/mouse_sensor.rs`（当前 DPI + 5 格横向 DPI 矩阵 + 轮询率方格 + 角度校正）**

```rust
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled,
    Window, div, prelude::FluentBuilder as _, px, rgb,
};
use gpui_component::{Sizable as _, switch::Switch};
use serde_json::{Value, json};

use crate::{editor::Editor, theme};

const MOUSE_POLLING_WIRELESS: &[u64] = &[125, 500, 1000, 2000, 4000, 8000];
const MOUSE_POLLING_WIRED: &[u64] = &[125, 500, 1000];

pub fn render(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let mut columns = Vec::new();

    if profile.get("dpi").is_some() || profile.get("dpiStages").is_some() {
        columns.push(render_dpi_card(editor, profile, window, cx));
    }
    if profile.get("pollingRate").is_some()
        || profile.get("pollingRateWireless").is_some()
        || profile.get("inGamePollingRate").is_some()
        || profile.get("rotation").is_some()
        || profile.get("selectedSensitivityMatcher").is_some()
    {
        columns.push(render_polling_card(editor, profile, window, cx));
    }

    div()
        .grid()
        .grid_cols(columns.len().clamp(1, 2) as u16)
        .gap_4()
        .children(columns)
        .into_any_element()
}

fn render_dpi_card(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let stages_enable = profile
        .pointer("/dpiStages/enable")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let has_stages = profile.get("dpiStages").is_some();

    let header_switch = has_stages.then(|| {
        Switch::new("dpi-stages-enable")
            .checked(stages_enable)
            .small()
            .label("多档位切换")
            .on_click(cx.listener(move |this, checked, window, cx| {
                this.apply("/dpiStages/enable", json!(*checked), window, cx);
            }))
            .into_any_element()
    });

    let mut body = div().flex().flex_col().gap_3();

    if let Some(dpi) = profile.get("dpi") {
        let x = dpi.get("x").and_then(Value::as_u64).unwrap_or(800);
        let y = dpi.get("y").and_then(Value::as_u64).unwrap_or(x);
        let x_ctrl = render_dpi_stepper(editor, "/dpi/x", x, window, cx);
        let y_ctrl = render_dpi_stepper(editor, "/dpi/y", y, window, cx);
        body = body
            .child(theme::inspector_row(
                "当前 X 轴灵敏度",
                "点击数值可直接内联输入或使用 ±100 步进",
                Some("/dpi/x".into()),
                editor.highlight_path.as_deref() == Some("/dpi/x"),
                x_ctrl,
            ))
            .child(theme::inspector_row(
                "当前 Y 轴灵敏度",
                "纵向灵敏度（通常与 X 轴保持一致）",
                Some("/dpi/y".into()),
                editor.highlight_path.as_deref() == Some("/dpi/y"),
                y_ctrl,
            ));
    }

    if let Some(stages) = profile.pointer("/dpiStages/stages").and_then(Value::as_array) {
        let active_1based = profile
            .pointer("/dpiStages/active")
            .and_then(Value::as_u64)
            .unwrap_or(1) as usize;
        let slots = stages
            .iter()
            .enumerate()
            .map(|(idx, stage)| {
                let stage_no = idx + 1;
                let active = stage_no == active_1based;
                let visible = stage
                    .get("visible")
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                let sx = stage.get("x").and_then(Value::as_u64).unwrap_or(800);
                let x_path = format!("/dpiStages/stages/{idx}/x");
                let vis_path = format!("/dpiStages/stages/{idx}/visible");
                let val_el = editor.render_inline_or_value(
                    &x_path,
                    sx.to_string(),
                    sx.to_string(),
                    px(64.),
                    window,
                    cx,
                );
                div()
                    .id(format!("dpi-slot-{idx}"))
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .p_2()
                    .rounded(px(5.))
                    .border_1()
                    .border_color(rgb(if active {
                        theme::RAZER_GREEN
                    } else {
                        theme::BORDER_STRONG
                    }))
                    .bg(rgb(if active {
                        theme::RAZER_GREEN_TINT
                    } else {
                        theme::BG_CONTROL
                    }))
                    .when(!visible, |slot| slot.opacity(0.5))
                    .cursor_pointer()
                    .hover(|s| s.border_color(rgb(theme::RAZER_GREEN)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        // 仅更新 1 基 active，不擅自覆盖独立的 /dpi 字段
                        this.apply("/dpiStages/active", json!(stage_no), window, cx);
                    }))
                    .child(
                        div()
                            .font_family("Cascadia Mono")
                            .text_size(px(10.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(if active {
                                theme::RAZER_GREEN
                            } else {
                                theme::TEXT_MUTED
                            }))
                            .child(format!("档位 {stage_no}")),
                    )
                    .child(val_el)
                    .child(
                        div()
                            .id(format!("dpi-vis-{idx}"))
                            .px(px(6.))
                            .py(px(1.))
                            .rounded(px(3.))
                            .bg(rgb(theme::BG_PANEL_HEADER))
                            .border_1()
                            .border_color(rgb(theme::BORDER_SUBTLE))
                            .text_size(px(9.5))
                            .text_color(rgb(theme::TEXT_SECONDARY))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.apply(&vis_path, json!(!visible), window, cx);
                            }))
                            .child(if visible { "循环显示" } else { "已隐藏" }),
                    )
            })
            .collect::<Vec<_>>();

        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .pt_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(rgb(theme::TEXT_SECONDARY))
                                .child("DPI 档位矩阵（点击卡片切换激活档位，点击数值编辑）"),
                        )
                        .child(
                            div()
                                .font_family("Cascadia Mono")
                                .text_size(px(11.))
                                .text_color(rgb(theme::RAZER_GREEN))
                                .child(format!("激活：档位 {active_1based}")),
                        ),
                )
                .child(div().flex().items_stretch().gap_2().children(slots)),
        );
    }

    theme::driver_panel(
        "DPI 与灵敏度档位",
        header_switch,
        None,
        None,
        body.into_any_element(),
    )
    .into_any_element()
}

fn render_dpi_stepper(
    editor: &mut Editor,
    path: &'static str,
    current: u64,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let dec = theme::stepper_button(format!("dec-{path}"), "−").on_click(cx.listener(
        move |this, _, window, cx| {
            let next = current.saturating_sub(100).max(100);
            this.apply(path, json!(next), window, cx);
        },
    ));
    let inc = theme::stepper_button(format!("inc-{path}"), "+").on_click(cx.listener(
        move |this, _, window, cx| {
            let next = (current + 100).min(35000);
            this.apply(path, json!(next), window, cx);
        },
    ));
    let center = editor.render_inline_or_value(
        path,
        format!("{current} DPI"),
        current.to_string(),
        px(88.),
        window,
        cx,
    );
    theme::stepper_shell(dec.into_any_element(), center, inc.into_any_element()).into_any_element()
}

fn render_polling_card(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let mut body = div().flex().flex_col().gap_3();

    if let Some(wireless) = profile.get("pollingRateWireless").and_then(Value::as_u64) {
        let boxes = MOUSE_POLLING_WIRELESS.iter().map(|&hz| {
            let label = if hz >= 1000 {
                format!("{}K", hz / 1000)
            } else {
                hz.to_string()
            };
            theme::polling_box(format!("wl-hz-{hz}"), label, wireless == hz).on_click(
                cx.listener(move |this, _, window, cx| {
                    this.apply("/pollingRateWireless", json!(hz), window, cx);
                }),
            )
        });
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(theme::TEXT_PRIMARY))
                                .child("无线轮询率 (Hz)"),
                        )
                        .child(
                            div()
                                .font_family("Cascadia Mono")
                                .text_size(px(11.))
                                .text_color(rgb(theme::RAZER_GREEN))
                                .child(format!("{wireless} Hz")),
                        ),
                )
                .child(div().flex().gap_1().children(boxes)),
        );
    }

    if let Some(wired) = profile.get("pollingRate").and_then(Value::as_u64) {
        let boxes = MOUSE_POLLING_WIRED.iter().map(|&hz| {
            theme::polling_box(format!("wd-hz-{hz}"), hz.to_string(), wired == hz).on_click(
                cx.listener(move |this, _, window, cx| {
                    this.apply("/pollingRate", json!(hz), window, cx);
                }),
            )
        });
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(theme::TEXT_PRIMARY))
                                .child("有线轮询率 (Hz)"),
                        )
                        .child(
                            div()
                                .font_family("Cascadia Mono")
                                .text_size(px(11.))
                                .text_color(rgb(theme::TEXT_SECONDARY))
                                .child(format!("{wired} Hz")),
                        ),
                )
                .child(div().flex().gap_1().children(boxes)),
        );
    }

    if let Some(ig) = profile.get("inGamePollingRate") {
        let enabled = ig.get("state").and_then(Value::as_u64).unwrap_or(0) == 1;
        let ig_wl = ig.get("wireless").and_then(Value::as_u64).unwrap_or(4000);
        let ig_wd = ig.get("wired").and_then(Value::as_u64).unwrap_or(1000);
        body = body.child(theme::inspector_row(
            "游戏内智能轮询率",
            format!("当前目标：有线 {ig_wd} Hz / 无线 {ig_wl} Hz"),
            Some("/inGamePollingRate".into()),
            editor.highlight_path.as_deref() == Some("/inGamePollingRate"),
            Switch::new("in-game-polling")
                .checked(enabled)
                .small()
                .on_click(cx.listener(|this, checked, window, cx| {
                    this.apply("/inGamePollingRate/state", json!(if *checked { 1 } else { 0 }), window, cx);
                }))
                .into_any_element(),
        ));
    }

    if let Some(rot) = profile.get("rotation") {
        let enabled = rot.get("isEnabled").and_then(Value::as_bool).unwrap_or(false);
        let val = rot.get("value").and_then(Value::as_i64).unwrap_or(0);
        let dec = theme::stepper_button("rot-dec", "−").on_click(cx.listener(
            move |this, _, window, cx| {
                this.apply("/rotation/value", json!((val - 1).clamp(-45, 45)), window, cx);
            },
        ));
        let inc = theme::stepper_button("rot-inc", "+").on_click(cx.listener(
            move |this, _, window, cx| {
                this.apply("/rotation/value", json!((val + 1).clamp(-45, 45)), window, cx);
            },
        ));
        let center = editor.render_inline_or_value(
            "/rotation/value",
            format!("{val}°"),
            val.to_string(),
            px(52.),
            window,
            cx,
        );
        let right = div()
            .flex()
            .items_center()
            .gap_2()
            .child(theme::stepper_shell(dec.into_any_element(), center, inc.into_any_element()))
            .child(
                Switch::new("rot-enable")
                    .checked(enabled)
                    .small()
                    .on_click(cx.listener(|this, checked, window, cx| {
                        this.apply("/rotation/isEnabled", json!(*checked), window, cx);
                    })),
            );
        body = body.child(theme::inspector_row(
            "传感器旋转角度校正",
            "补偿握姿与自然水平摆动夹角（-45° 至 +45°）",
            Some("/rotation".into()),
            editor.highlight_path.as_deref() == Some("/rotation"),
            right.into_any_element(),
        ));
    }

    theme::driver_panel(
        "轮询率与传感器校准",
        None,
        None,
        None,
        body.into_any_element(),
    )
    .into_any_element()
}
```

- [x] **Step 2: 创建 `src-gpui/src/panels/mouse_curve.rs`（示波器动态灵敏度曲线 + 可展开控制点精确表）**

```rust
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Styled, Window, canvas, div, prelude::FluentBuilder as _, px, rgb,
};
use gpui_component::{
    Disableable as _, IconName, Sizable as _,
    button::{Button, ButtonVariants as _},
    switch::Switch,
};
use serde_json::{Value, json};
use synapse4_core::CurvePoint;

use crate::{
    chart::{self, CURVE_PATH, MODE_CUSTOM, Plot},
    editor::Editor,
    panels::drawers,
    theme,
};

pub fn render(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let Some(curve) = profile.pointer(CURVE_PATH) else {
        return div().into_any_element();
    };
    let points = editor
        .drag
        .as_ref()
        .map(|d| d.preview.clone())
        .unwrap_or_else(|| chart::points(curve));
    let reference = Vec::new();
    let paint_points = points.clone();
    let (x_max, y_max) = chart::extents(&points, &reference);
    let selected = editor.selected_point;
    let hover = editor.hover_point;
    let plot_cell = editor.plot.clone();
    let mode = chart::mode(curve);
    let can_edit = mode == MODE_CUSTOM;
    let enabled = curve.get("state").and_then(Value::as_u64).unwrap_or(0) == 1;
    let expanded = editor.curve_expanded;

    let active_pt = hover
        .or(selected)
        .and_then(|idx| points.get(idx).copied().map(|p| (idx, p)));
    let telemetry = active_pt.map_or_else(
        || "悬浮或点击控制点查看坐标 · 自定义模式可拖拽与双击插入".to_owned(),
        |(idx, p)| format!("P{idx}   速度 {:.2} counts/ms   倍率 {:.2}×", p.x, p.y),
    );

    let mode_pills = theme::pill_track().children(
        [(0, "经典"), (1, "自然"), (2, "跳跃"), (3, "自定义")]
            .into_iter()
            .map(|(val, label)| {
                theme::pill_item(format!("curve-mode-{val}"), label, mode == val).on_click(
                    cx.listener(move |this, _, window, cx| {
                        if let Some(mut next) = this.curve().cloned() {
                            next["mode"] = json!(val);
                            this.selected_point = None;
                            this.hover_point = None;
                            this.drag = None;
                            this.apply(CURVE_PATH, next, window, cx);
                        }
                    }),
                )
            }),
    );

    let right_controls = div()
        .flex()
        .items_center()
        .gap_2()
        .child(mode_pills)
        .child(
            Button::new("curve-expand-btn")
                .label(if expanded { "收起精调表" } else { "展开精调表" })
                .xsmall()
                .outline()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.curve_expanded = !this.curve_expanded;
                    cx.notify();
                })),
        );

    let canvas_height = if expanded { px(310.) } else { px(250.) };
    let y_ticks = [y_max, y_max * 0.75, y_max * 0.5, y_max * 0.25, 0.0];
    let x_ticks = [0.0, x_max / 3.0, x_max * 2.0 / 3.0, x_max];

    let plot_box = div()
        .relative()
        .w_full()
        .h(canvas_height)
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(theme::BORDER_STRONG))
        .bg(rgb(theme::BG_CHROME))
        .on_mouse_down(MouseButton::Left, cx.listener(Editor::chart_down))
        .on_mouse_move(cx.listener(Editor::chart_move))
        .on_mouse_up(MouseButton::Left, cx.listener(Editor::chart_up))
        .on_mouse_up_out(MouseButton::Left, cx.listener(Editor::chart_up))
        .child(
            canvas(
                move |bounds, _, _| {
                    let plot = Plot::new(bounds, x_max, y_max);
                    plot_cell.set(Some(plot));
                    plot
                },
                move |_, plot, window, _| {
                    chart::paint(plot, &paint_points, &reference, selected, hover, window)
                },
            )
            .size_full(),
        )
        // Y 轴刻度数值
        .child(
            div()
                .absolute()
                .left(px(6.))
                .top(px(10.))
                .bottom(px(24.))
                .w(px(36.))
                .flex()
                .flex_col()
                .justify_between()
                .children(y_ticks.into_iter().map(|v| {
                    div()
                        .font_family("Cascadia Mono")
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(format!("{v:.1}×"))
                })),
        )
        // X 轴刻度数值
        .child(
            div()
                .absolute()
                .left(px(44.))
                .right(px(14.))
                .bottom(px(6.))
                .flex()
                .justify_between()
                .children(x_ticks.into_iter().map(|v| {
                    div()
                        .font_family("Cascadia Mono")
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(format!("{v:.0}"))
                })),
        )
        // 顶部实时坐标遥测条
        .child(
            div()
                .absolute()
                .right_3()
                .top_2()
                .px_2()
                .py(px(3.))
                .rounded(px(4.))
                .border_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .bg(rgb(theme::BG_PANEL))
                .font_family("Cascadia Mono")
                .text_size(px(10.5))
                .text_color(rgb(if active_pt.is_some() {
                    theme::RAZER_GREEN
                } else {
                    theme::TEXT_SECONDARY
                }))
                .child(telemetry),
        );

    let bottom_bar = div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .mt_2()
        .child(
            div()
                .font_family("Cascadia Mono")
                .text_size(px(11.))
                .text_color(rgb(theme::TEXT_MUTED))
                .child(format!("{} 个控制点 · Fritsch-Carlson 单调样条 → 250 点查找表", points.len())),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    Button::new("curve-lut-btn")
                        .label("250 点采样表")
                        .xsmall()
                        .outline()
                        .on_click(cx.listener(|this, _, window, cx| {
                            drawers::open_lut_sheet(this, window, cx);
                        })),
                )
                .when(can_edit, |row| {
                    row.child(
                        Button::new("curve-norm-btn")
                            .label("规整 0.01")
                            .xsmall()
                            .outline()
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(c) = this.curve() {
                                    let res = chart::normalize(c);
                                    this.apply_curve(res, window, cx);
                                }
                            })),
                    )
                }),
        );

    let left_pane = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(plot_box)
        .child(bottom_bar);

    let main_content = if expanded {
        let table_pane = render_points_table(editor, &points, can_edit, window, cx);
        div()
            .flex()
            .items_start()
            .gap_4()
            .child(left_pane)
            .child(div().w(px(330.)).flex_none().child(table_pane))
            .into_any_element()
    } else {
        left_pane.into_any_element()
    };

    theme::driver_panel(
        "动态灵敏度",
        Some(
            Switch::new("curve-enable")
                .checked(enabled)
                .small()
                .on_click(cx.listener(|this, checked, window, cx| {
                    if let Some(mut next) = this.curve().cloned() {
                        next["state"] = json!(if *checked { 1 } else { 0 });
                        this.apply(CURVE_PATH, next, window, cx);
                    }
                }))
                .into_any_element(),
        ),
        Some(right_controls.into_any_element()),
        Some("选择你喜欢的鼠标速度响应曲线或自定义加速输出。".into()),
        main_content,
    )
    .into_any_element()
}

fn render_points_table(
    editor: &mut Editor,
    points: &[CurvePoint],
    can_edit: bool,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let selected = editor.selected_point;
    let header = div()
        .flex()
        .items_center()
        .justify_between()
        .pb_2()
        .border_b_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_PRIMARY))
                .child("控制点精确数值表"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(
                    Button::new("pt-add")
                        .icon(IconName::Plus)
                        .label("加点")
                        .xsmall()
                        .outline()
                        .disabled(!can_edit || points.len() >= 8)
                        .on_click(cx.listener(|this, _, window, cx| {
                            let pt = this
                                .curve()
                                .map(chart::points)
                                .and_then(|pts| pts.get(pts.len().saturating_sub(2)).copied())
                                .unwrap_or(CurvePoint { x: 20., y: 1. });
                            this.add_point(CurvePoint { x: pt.x + 10., y: pt.y }, window, cx);
                        })),
                )
                .child(
                    Button::new("pt-del")
                        .icon(IconName::Delete)
                        .xsmall()
                        .ghost()
                        .disabled(!can_edit || selected.is_none_or(|i| i == 0) || points.len() <= 2)
                        .on_click(cx.listener(|this, _, window, cx| this.remove_point(window, cx))),
                ),
        );

    let rows = points
        .iter()
        .enumerate()
        .map(|(idx, &pt)| {
            let is_sel = selected == Some(idx);
            let x_path = format!("{CURVE_PATH}/points/{idx}/x");
            let y_path = format!("{CURVE_PATH}/points/{idx}/y");
            let x_el = if can_edit && idx > 0 {
                editor.render_inline_or_value(
                    &x_path,
                    format!("{:.2}", pt.x),
                    format!("{:.2}", pt.x),
                    px(68.),
                    window,
                    cx,
                )
            } else {
                div()
                    .font_family("Cascadia Mono")
                    .text_size(px(11.5))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(format!("{:.2}", pt.x))
                    .into_any_element()
            };
            let y_el = if can_edit {
                editor.render_inline_or_value(
                    &y_path,
                    format!("{:.2}×", pt.y),
                    format!("{:.2}", pt.y),
                    px(68.),
                    window,
                    cx,
                )
            } else {
                div()
                    .font_family("Cascadia Mono")
                    .text_size(px(11.5))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(format!("{:.2}×", pt.y))
                    .into_any_element()
            };

            div()
                .id(format!("pt-row-{idx}"))
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .px_2()
                .py(px(6.))
                .rounded(px(4.))
                .border_b_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .when(is_sel, |row| row.bg(rgb(theme::RAZER_GREEN_TINT)))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(theme::BG_HOVER)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.selected_point = Some(idx);
                    cx.notify();
                }))
                .child(
                    div()
                        .w(px(52.))
                        .font_family("Cascadia Mono")
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(if is_sel {
                            theme::RAZER_GREEN
                        } else {
                            theme::TEXT_MUTED
                        }))
                        .child(if idx == 0 {
                            "P0 起点".to_owned()
                        } else {
                            format!("P{idx}")
                        }),
                )
                .child(x_el)
                .child(y_el)
        })
        .collect::<Vec<_>>();

    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .bg(rgb(theme::BG_CONTROL))
        .child(header)
        .when(!can_edit, |col| {
            col.child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("当前为官方预设曲线，切换「自定义」即可直接编辑坐标。"),
            )
        })
        .children(rows)
        .into_any_element()
}
```

---

### Task 8: 实现键盘雷云 4 驱动风格全览面板（`keyboard_visual.rs`、`keyboard_magnetic.rs`、`keyboard_competitive.rs`）

**Files:**
- Create: `src-gpui/src/panels/keyboard_visual.rs`
- Create: `src-gpui/src/panels/keyboard_magnetic.rs`
- Create: `src-gpui/src/panels/keyboard_competitive.rs`

- [x] **Step 1: 创建 `src-gpui/src/panels/keyboard_visual.rs`（精简交互 TKL 键位轮廓图 + `[ 标准 | Hypershift ]` 胶囊层切换 + 单键定位辅助函数）**

```rust
use std::collections::HashMap;

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled,
    Window, div, prelude::FluentBuilder as _, px, rgb,
};
use serde_json::Value;

use crate::{editor::Editor, schema, theme};

/// 返回当前选中键在 `/mappings` 中的数组下标与子 `mapping[]` 中目标配置下标。
/// 优先命中 `outputType == "keyboardGroup"` 或首个包含 `rapidTrigger`/`actuationPoint` 的子项。
pub fn locate_key_mapping(
    profile: &Value,
    input_id: &str,
    hypershift: bool,
) -> Option<(usize, usize)> {
    let items = profile.get("mappings")?.as_array()?;
    let entry_idx = items.iter().position(|item| {
        item.get("inputID").and_then(Value::as_str) == Some(input_id)
            && item.get("isHyperShift").and_then(Value::as_bool).unwrap_or(false) == hypershift
    })?;
    let sub_list = items[entry_idx].get("mapping")?.as_array()?;
    let sub_idx = sub_list
        .iter()
        .position(|m| m.get("outputType").and_then(Value::as_str) == Some("keyboardGroup"))
        .or_else(|| {
            sub_list
                .iter()
                .position(|m| m.get("rapidTrigger").is_some() || m.get("actuationPoint").is_some())
        })
        .unwrap_or(0);
    Some((entry_idx, sub_idx))
}

/// 收集当前层所有含 `KEY_*` 的自定义键位及其简短磁轴摘要。
pub fn layer_key_summaries(profile: &Value, hypershift: bool) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Some(items) = profile.get("mappings").and_then(Value::as_array) else {
        return map;
    };
    for item in items {
        if item.get("isHyperShift").and_then(Value::as_bool).unwrap_or(false) != hypershift {
            continue;
        }
        let Some(id) = item.get("inputID").and_then(Value::as_str) else {
            continue;
        };
        let summary = item
            .get("mapping")
            .and_then(Value::as_array)
            .and_then(|arr| {
                arr.iter()
                    .find(|m| m.get("outputType").and_then(Value::as_str) == Some("keyboardGroup"))
                    .or_else(|| arr.first())
            })
            .and_then(|m| m.pointer("/actuationPoint/0"))
            .and_then(Value::as_f64)
            .map(|raw| format!("{:.1}", schema::raw_actuation_to_mm(raw)))
            .unwrap_or_else(|| "●".to_owned());
        map.insert(id.to_owned(), summary);
    }
    map
}

const TKL_ROWS: &[&[(&str, &str, f32)]] = &[
    &[
        ("KEY_ESCAPE", "ESC", 1.0),
        ("KEY_F1", "F1", 1.0),
        ("KEY_F2", "F2", 1.0),
        ("KEY_F3", "F3", 1.0),
        ("KEY_F4", "F4", 1.0),
        ("KEY_F5", "F5", 1.0),
        ("KEY_F6", "F6", 1.0),
        ("KEY_F7", "F7", 1.0),
        ("KEY_F8", "F8", 1.0),
        ("KEY_F9", "F9", 1.0),
        ("KEY_F10", "F10", 1.0),
        ("KEY_F11", "F11", 1.0),
        ("KEY_F12", "F12", 1.0),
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
    ],
];

pub fn render(
    editor: &mut Editor,
    profile: &Value,
    _window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let hypershift = editor.kb_hypershift;
    let summaries = layer_key_summaries(profile, hypershift);
    let selected_key = editor.kb_selected_key.clone();

    let rows = TKL_ROWS
        .iter()
        .enumerate()
        .map(|(row_idx, keys)| {
            let caps = keys
                .iter()
                .map(|&(id, label, units)| {
                    let configured = summaries.get(id);
                    let is_sel = selected_key.as_deref() == Some(id);
                    let key_id = id.to_owned();
                    let w = px(units * 38.0 + (units - 1.0).max(0.0) * 4.0);
                    div()
                        .id(format!("kb-cap-{row_idx}-{id}"))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .w(w)
                        .h(px(34.))
                        .rounded(px(4.))
                        .border_1()
                        .border_b_2()
                        .border_color(rgb(if is_sel {
                            theme::RAZER_GREEN
                        } else if configured.is_some() {
                            0x2d6b24
                        } else {
                            0x262c34
                        }))
                        .bg(rgb(if is_sel {
                            theme::RAZER_GREEN_TINT
                        } else if configured.is_some() {
                            0x141d15
                        } else {
                            theme::BG_CONTROL
                        }))
                        .when(configured.is_some(), |cap| {
                            cap.cursor_pointer()
                                .hover(|s| s.border_color(rgb(theme::RAZER_GREEN)))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.kb_selected_key = Some(key_id.clone());
                                    this.sync_widget_states(window, cx);
                                    cx.notify();
                                }))
                        })
                        .child(
                            div()
                                .font_family("Cascadia Mono")
                                .text_size(px(10.))
                                .font_weight(if configured.is_some() {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(rgb(if is_sel {
                                    theme::RAZER_GREEN
                                } else if configured.is_some() {
                                    theme::TEXT_PRIMARY
                                } else {
                                    theme::TEXT_MUTED
                                }))
                                .child(label),
                        )
                        .when_some(configured, |cap, val| {
                            cap.child(
                                div()
                                    .font_family("Cascadia Mono")
                                    .text_size(px(8.5))
                                    .text_color(rgb(theme::CURVE_AMBER))
                                    .child(val.clone()),
                            )
                        })
                })
                .collect::<Vec<_>>();
            div().flex().items_center().gap(px(4.)).children(caps)
        })
        .collect::<Vec<_>>();

    let layer_switch = theme::pill_track()
        .child(theme::pill_item("kb-layer-normal", "标准", !hypershift).on_click(cx.listener(
            |this, _, window, cx| {
                this.kb_hypershift = false;
                this.sync_widget_states(window, cx);
                cx.notify();
            },
        )))
        .child(theme::pill_item("kb-layer-hs", "Hypershift", hypershift).on_click(cx.listener(
            |this, _, window, cx| {
                this.kb_hypershift = true;
                this.sync_widget_states(window, cx);
                cx.notify();
            },
        )));

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .p_4()
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .bg(rgb(theme::BG_CHROME))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .p_3()
                .rounded(px(7.))
                .border_1()
                .border_color(rgb(theme::BORDER_STRONG))
                .bg(rgb(theme::BG_CANVAS))
                .children(rows),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .w_full()
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(format!(
                            "高亮键位（{} 键）含单键磁轴/映射配置，点击键帽联动下方单键触发与 Rapid Trigger 精调",
                            summaries.len()
                        )),
                )
                .child(layer_switch),
        )
        .into_any_element()
}
```

- [x] **Step 2: 创建 `src-gpui/src/panels/keyboard_magnetic.rs`（有线轮询率、开关的死区、全局触发+垂直标尺、单键 Rapid Trigger、Continuous RT）**

```rust
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled,
    Window, div, prelude::FluentBuilder as _, px, rgb, rgba,
};
use gpui_component::{Sizable as _, checkbox::Checkbox, slider::Slider, switch::Switch};
use serde_json::{Value, json};

use crate::{editor::Editor, panels::keyboard_visual, schema, theme};

const KB_POLLING_RATES: &[u64] = &[125, 250, 500, 1000, 2000, 4000, 8000];

/// 渲染键盘「自定义」区右侧的轮询率与开关死区卡片（按字段存在性显隐）。
pub fn render_polling_and_deadzone(
    _editor: &mut Editor,
    profile: &Value,
    _window: &mut Window,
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
            .child(div().flex().gap_1().children(boxes))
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
            )
            .into_any_element(),
        );
    }

    if let Some(dz) = profile.pointer("/bottomDeadzone/value").and_then(Value::as_str) {
        let current = dz.to_owned();
        let track = theme::pill_track().children(schema::DEADZONE_OPTIONS.iter().map(|&(k, label)| {
            let active = current.eq_ignore_ascii_case(k);
            theme::pill_item(format!("dz-{k}"), label, active).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.apply("/bottomDeadzone/value", json!(k), window, cx);
                },
            ))
        }));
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
                div().child(track).into_any_element(),
            )
            .into_any_element(),
        );
    }

    cards
}

/// 渲染键盘「02 触发与 Rapid Trigger」完整区块。
pub fn render_trigger_section(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let mut left_col = Vec::new();
    let mut right_col = Vec::new();

    if let Some(act) = profile.get("actuationPoint") {
        left_col.push(render_global_actuation_card(editor, act, window, cx));
    }
    if let Some(rt_card) = render_selected_key_rt_card(editor, profile, window, cx) {
        right_col.push(rt_card);
    }
    if let Some(crt) = profile
        .get("continuousRapidTrigger")
        .and_then(Value::as_bool)
    {
        right_col.push(
            theme::driver_panel(
                "CONTINUOUS RAPID TRIGGER",
                Some(
                    Switch::new("kb-continuous-rt")
                        .checked(crt)
                        .small()
                        .on_click(cx.listener(|this, checked, window, cx| {
                            this.apply("/continuousRapidTrigger", json!(*checked), window, cx);
                        }))
                        .into_any_element(),
                ),
                None,
                Some("启用后，此功能会在你向下按某键时激活按键触发，并在按键复位时重置该键。".into()),
                div()
                    .font_family("Cascadia Mono")
                    .text_size(px(11.))
                    .text_color(rgb(if crt { theme::RAZER_GREEN } else { theme::TEXT_MUTED }))
                    .child(if crt { "状态：已启用" } else { "状态：未启用" })
                    .into_any_element(),
            )
            .into_any_element(),
        );
    }

    div()
        .grid()
        .grid_cols(2)
        .gap_4()
        .child(div().flex().flex_col().gap_4().children(left_col))
        .child(div().flex().flex_col().gap_4().children(right_col))
        .into_any_element()
}

fn render_global_actuation_card(
    editor: &mut Editor,
    act: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let down = act.get("0").and_then(Value::as_f64).unwrap_or(1.2);
    let up = act.get("1").and_then(Value::as_f64).unwrap_or(down);

    // 0.1 mm – 4.0 mm 垂直行程可视化标尺（180px 高）
    let track_h = 160.0_f32;
    let to_y = |mm: f64| -> f32 { (((mm.clamp(0.1, 4.0) - 0.1) / 3.9) as f32) * track_h };
    let y_down = to_y(down);
    let y_up = to_y(up);

    let ruler = div()
        .relative()
        .w(px(130.))
        .h(px(track_h + 24.))
        .rounded(px(5.))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .bg(rgb(theme::BG_CHROME))
        .px_3()
        .py_2()
        .child(
            div()
                .absolute()
                .left(px(58.))
                .top(px(12.))
                .w(px(3.))
                .h(px(track_h))
                .rounded_full()
                .bg(rgb(0x232a32)),
        )
        .child(
            div()
                .absolute()
                .left(px(58.))
                .top(px(12.))
                .w(px(3.))
                .h(px(y_down.max(4.)))
                .rounded_full()
                .bg(rgb(theme::RAZER_GREEN)),
        )
        // 按下触发标记
        .child(
            div()
                .absolute()
                .left(px(8.))
                .top(px(4. + y_down))
                .px(px(5.))
                .py(px(1.))
                .rounded(px(3.))
                .bg(rgb(theme::RAZER_GREEN_TINT))
                .border_1()
                .border_color(rgb(theme::RAZER_GREEN))
                .font_family("Cascadia Mono")
                .text_size(px(9.5))
                .text_color(rgb(theme::RAZER_GREEN))
                .child(format!("↓ {down:.1}mm")),
        )
        // 抬起重置标记
        .child(
            div()
                .absolute()
                .right(px(6.))
                .top(px(4. + y_up))
                .px(px(5.))
                .py(px(1.))
                .rounded(px(3.))
                .bg(rgb(theme::BG_PANEL_HEADER))
                .border_1()
                .border_color(rgb(theme::BORDER_STRONG))
                .font_family("Cascadia Mono")
                .text_size(px(9.5))
                .text_color(rgb(theme::TEXT_SECONDARY))
                .child(format!("↑ {up:.1}")),
        );

    let down_ctrl = render_mm_stepper(editor, "/actuationPoint/0", down, window, cx);
    let up_ctrl = render_mm_stepper(editor, "/actuationPoint/1", up, window, cx);

    let body = div()
        .flex()
        .items_center()
        .gap_4()
        .child(ruler)
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap_2()
                .child(theme::inspector_row(
                    "按下触发点",
                    "范围 0.1 mm – 4.0 mm，越小越灵敏",
                    Some("/actuationPoint/0".into()),
                    editor.highlight_path.as_deref() == Some("/actuationPoint/0"),
                    down_ctrl,
                ))
                .child(theme::inspector_row(
                    "抬起重置点",
                    "按键回弹释放触发的复位行程",
                    Some("/actuationPoint/1".into()),
                    editor.highlight_path.as_deref() == Some("/actuationPoint/1"),
                    up_ctrl,
                )),
        );

    theme::driver_panel(
        "触发",
        None,
        Some(
            div()
                .font_family("Cascadia Mono")
                .text_size(px(11.))
                .text_color(rgb(theme::TEXT_MUTED))
                .child("0.1 mm – 4.0 mm")
                .into_any_element(),
        ),
        Some("设置激活击键操作的触发点。".into()),
        body.into_any_element(),
    )
    .into_any_element()
}

fn render_mm_stepper(
    editor: &mut Editor,
    path: &'static str,
    val: f64,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let dec = theme::stepper_button(format!("dec-{path}"), "−").on_click(cx.listener(
        move |this, _, window, cx| {
            let next = (((val - 0.1).clamp(0.1, 4.0)) * 10.0).round() / 10.0;
            this.apply(path, json!(next), window, cx);
        },
    ));
    let inc = theme::stepper_button(format!("inc-{path}"), "+").on_click(cx.listener(
        move |this, _, window, cx| {
            let next = (((val + 0.1).clamp(0.1, 4.0)) * 10.0).round() / 10.0;
            this.apply(path, json!(next), window, cx);
        },
    ));
    let center = editor.render_inline_or_value(
        path,
        format!("{val:.1} mm"),
        format!("{val:.1}"),
        px(72.),
        window,
        cx,
    );
    theme::stepper_shell(dec.into_any_element(), center, inc.into_any_element()).into_any_element()
}

fn render_selected_key_rt_card(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> Option<AnyElement> {
    let hypershift = editor.kb_hypershift;
    let key_id = editor.kb_selected_key.clone().or_else(|| {
        profile
            .get("mappings")?
            .as_array()?
            .iter()
            .find(|item| {
                item.get("isHyperShift").and_then(Value::as_bool).unwrap_or(false) == hypershift
            })
            .and_then(|item| item.get("inputID"))
            .and_then(Value::as_str)
            .map(str::to_owned)
    })?;
    let (entry_idx, sub_idx) = keyboard_visual::locate_key_mapping(profile, &key_id, hypershift)?;
    let sub_ptr = format!("/mappings/{entry_idx}/mapping/{sub_idx}");
    let sub = profile.pointer(&sub_ptr)?;

    let raw_down = sub.pointer("/actuationPoint/0").and_then(Value::as_f64).unwrap_or(4914.0);
    let raw_up = sub.pointer("/actuationPoint/1").and_then(Value::as_f64).unwrap_or(raw_down);
    let down_mm = schema::raw_actuation_to_mm(raw_down);
    let up_mm = schema::raw_actuation_to_mm(raw_up);

    let rt = sub.get("rapidTrigger");
    let make = rt.and_then(|r| r.get("makeSensitivity")).and_then(Value::as_f64).unwrap_or(10.0);
    let brk = rt.and_then(|r| r.get("breakSensitivity")).and_then(Value::as_f64).unwrap_or(make);
    let up_stroke = rt.and_then(|r| r.get("isEnableUpStroke")).and_then(Value::as_bool).unwrap_or(false);
    let make_mm = schema::rapid_trigger_to_mm(make);
    let brk_mm = schema::rapid_trigger_to_mm(brk);

    let down_ptr = format!("{sub_ptr}/actuationPoint/0");
    let up_ptr = format!("{sub_ptr}/actuationPoint/1");
    let make_ptr = format!("{sub_ptr}/rapidTrigger/makeSensitivity");
    let brk_ptr = format!("{sub_ptr}/rapidTrigger/breakSensitivity");
    let up_stroke_ptr = format!("{sub_ptr}/rapidTrigger/isEnableUpStroke");

    let mut body = div().flex().flex_col().gap_3();

    // 单键触发刻度（带毫米参考 + 步进，定向写回 keyboardGroup）
    let act_dec = {
        let ptr = down_ptr.clone();
        theme::stepper_button("key-act-dec", "−").on_click(cx.listener(move |this, _, window, cx| {
            let next_mm = (down_mm - 0.1).clamp(0.1, 4.0);
            this.apply(&ptr, json!(schema::mm_to_raw_actuation(next_mm)), window, cx);
        }))
    };
    let act_inc = {
        let ptr = down_ptr.clone();
        theme::stepper_button("key-act-inc", "+").on_click(cx.listener(move |this, _, window, cx| {
            let next_mm = (down_mm + 0.1).clamp(0.1, 4.0);
            this.apply(&ptr, json!(schema::mm_to_raw_actuation(next_mm)), window, cx);
        }))
    };
    let act_center = editor.render_inline_or_value(
        &down_ptr,
        format!("{down_mm:.2} mm"),
        (raw_down.round() as u64).to_string(),
        px(78.),
        window,
        cx,
    );
    body = body.child(theme::inspector_row(
        format!("单键按下触发 · {}", schema::clean_key_name(&key_id)),
        format!("原始刻度 {}（抬起参考 {up_mm:.2} mm · 原始 {}）", raw_down.round() as u64, raw_up.round() as u64),
        Some(up_ptr.into()),
        false,
        theme::stepper_shell(act_dec.into_any_element(), act_center, act_inc.into_any_element()).into_any_element(),
    ));

    if rt.is_some() {
        if let Some(slider_state) = &editor.rt_slider {
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .text_size(px(11.))
                            .child(div().text_color(rgb(theme::TEXT_SECONDARY)).child("下击触发灵敏度"))
                            .child(
                                div()
                                    .font_family("Cascadia Mono")
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::CURVE_AMBER))
                                    .child(format!("↓ {make_mm:.1} mm（原始 {}）", make.round() as u64)),
                            ),
                    )
                    .child(Slider::new(slider_state))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .font_family("Cascadia Mono")
                            .text_size(px(10.))
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("0.1 mm (高)")
                            .child("1.0 mm (低)"),
                    ),
            );
        }

        if make_mm < 0.4 {
            body = body.child(
                div()
                    .p_2()
                    .rounded(px(4.))
                    .bg(rgba(0xf59e0b1a))
                    .border_1()
                    .border_color(rgba(0xf59e0b44))
                    .text_size(px(11.))
                    .text_color(rgb(theme::CURVE_AMBER))
                    .child("将快速触发灵敏度设置为低于 0.4 毫米可能会导致按键灵敏度过高，从而提高输入错误的几率。"),
            );
        }

        body = body.child(
            Checkbox::new("kb-rt-upstroke")
                .checked(up_stroke)
                .label("独立的上收/下击灵敏度")
                .on_click(cx.listener(move |this, checked, window, cx| {
                    this.apply(&up_stroke_ptr, json!(*checked), window, cx);
                })),
        );

        if up_stroke {
            let b_dec = {
                let ptr = brk_ptr.clone();
                theme::stepper_button("rt-brk-dec", "−").on_click(cx.listener(move |this, _, window, cx| {
                    let next = (brk.round() as u64).saturating_sub(1).max(1);
                    this.apply(&ptr, json!(next), window, cx);
                }))
            };
            let b_inc = {
                let ptr = brk_ptr.clone();
                theme::stepper_button("rt-brk-inc", "+").on_click(cx.listener(move |this, _, window, cx| {
                    let next = ((brk.round() as u64) + 1).min(10);
                    this.apply(&ptr, json!(next), window, cx);
                }))
            };
            let b_center = editor.render_inline_or_value(
                &brk_ptr,
                format!("↑ {brk_mm:.1} mm"),
                (brk.round() as u64).to_string(),
                px(74.),
                window,
                cx,
            );
            body = body.child(theme::inspector_row(
                "上收重置灵敏度",
                format!("写回路径 {make_ptr} / {brk_ptr}（0.1 mm 刻度）"),
                None,
                false,
                theme::stepper_shell(b_dec.into_any_element(), b_center, b_inc.into_any_element()).into_any_element(),
            ));
        }
    }

    Some(
        theme::driver_panel(
            format!(
                "RAPID TRIGGER · {} ({})",
                schema::clean_key_name(&key_id),
                if hypershift { "Hypershift" } else { "标准层" }
            ),
            None,
            None,
            Some("根据移动方向而不是固定点来触发和重置按键。".into()),
            body.into_any_element(),
        )
        .into_any_element(),
    )
}
```

- [x] **Step 3: 创建 `src-gpui/src/panels/keyboard_competitive.rs`（游戏模式、游戏手柄输入自定义、SNAP TAP、SNAP FLEX、双键敲击优先、中断键）**

```rust
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, Styled, Window, div,
    prelude::FluentBuilder as _, px, rgb,
};
use gpui_component::{
    IconName, Sizable as _,
    button::{Button, ButtonVariants as _},
    checkbox::Checkbox,
    switch::Switch,
};
use serde_json::{Value, json};

use crate::{editor::Editor, panels::drawers, schema, theme};

/// 渲染键盘「01 键位与自定义」中的游戏模式 + 游戏手柄输入自定义卡片。
pub fn render_gaming_and_gamepad(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> Vec<AnyElement> {
    let mut cards = Vec::new();

    if let Some(gm) = profile.get("gamingMode") {
        let on = gm.get("state").and_then(Value::as_u64).unwrap_or(0) == 1;
        let dis_win = gm.get("isWindowsKeyDisabled").and_then(Value::as_bool).unwrap_or(false);
        let dis_tab = gm.get("isAltTabDisabled").and_then(Value::as_bool).unwrap_or(false);
        let dis_f4 = gm.get("isAltF4Disabled").and_then(Value::as_bool).unwrap_or(false);

        let mut body = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("当游戏模式启用时："),
            )
            .child(
                Checkbox::new("gm-win")
                    .checked(dis_win)
                    .label("禁用 Windows 键")
                    .on_click(cx.listener(|this, checked, window, cx| {
                        this.apply("/gamingMode/isWindowsKeyDisabled", json!(*checked), window, cx);
                    })),
            )
            .child(
                Checkbox::new("gm-alttab")
                    .checked(dis_tab)
                    .label("禁用 Alt + Tab")
                    .on_click(cx.listener(|this, checked, window, cx| {
                        this.apply("/gamingMode/isAltTabDisabled", json!(*checked), window, cx);
                    })),
            )
            .child(
                Checkbox::new("gm-altf4")
                    .checked(dis_f4)
                    .label("禁用 Alt + F4")
                    .on_click(cx.listener(|this, checked, window, cx| {
                        this.apply("/gamingMode/isAltF4Disabled", json!(*checked), window, cx);
                    })),
            );

        if let Some(combos) = gm.pointer("/customGameMode/combos").and_then(Value::as_array) {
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
            for (idx, combo) in combos.iter().enumerate() {
                let c_on = combo.get("enabled").and_then(Value::as_bool).unwrap_or(false);
                let k1 = combo.get("key1").and_then(Value::as_str).unwrap_or("");
                let k2 = combo.get("key2").and_then(Value::as_str).unwrap_or("");
                let en_ptr = format!("/gamingMode/customGameMode/combos/{idx}/enabled");
                let k1_ptr = format!("/gamingMode/customGameMode/combos/{idx}/key1");
                let k2_ptr = format!("/gamingMode/customGameMode/combos/{idx}/key2");
                let k1_el = editor.render_inline_or_value(
                    &k1_ptr,
                    schema::clean_key_name(k1),
                    k1.to_owned(),
                    px(68.),
                    window,
                    cx,
                );
                let k2_el = editor.render_inline_or_value(
                    &k2_ptr,
                    schema::clean_key_name(k2),
                    k2.to_owned(),
                    px(68.),
                    window,
                    cx,
                );
                body = body.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            Checkbox::new(format!("gm-combo-{idx}"))
                                .checked(c_on)
                                .label(format!("组合 {}", idx + 1))
                                .on_click(cx.listener(move |this, checked, window, cx| {
                                    this.apply(&en_ptr, json!(*checked), window, cx);
                                })),
                        )
                        .child(div().flex().items_center().gap_2().child(k1_el).child(k2_el)),
                );
            }
        }

        cards.push(
            theme::driver_panel(
                "游戏模式",
                Some(
                    Switch::new("gm-state")
                        .checked(on)
                        .small()
                        .on_click(cx.listener(|this, checked, window, cx| {
                            this.apply("/gamingMode/state", json!(if *checked { 1 } else { 0 }), window, cx);
                        }))
                        .into_any_element(),
                ),
                Some(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(theme::keycap_badge("FN", false))
                        .child(div().text_size(px(11.)).text_color(rgb(theme::TEXT_MUTED)).child("+"))
                        .child(theme::keycap_badge("F10", false))
                        .into_any_element(),
                ),
                None,
                body.into_any_element(),
            )
            .into_any_element(),
        );
    }

    let has_passthrough = profile.get("isEnableKeyboardKeys").is_some();
    let has_override = profile.get("isGamepadOverride").is_some();
    if has_passthrough || has_override {
        let mut body = div().flex().flex_col().gap_1();
        if let Some(en) = profile.get("isEnableKeyboardKeys").and_then(Value::as_bool) {
            body = body.child(theme::inspector_row(
                "键盘输入直通",
                "即使按键已映射到摇杆控制操作，也允许键盘输入。",
                Some("/isEnableKeyboardKeys".into()),
                editor.highlight_path.as_deref() == Some("/isEnableKeyboardKeys"),
                Switch::new("kb-passthrough")
                    .checked(en)
                    .small()
                    .on_click(cx.listener(|this, checked, window, cx| {
                        this.apply("/isEnableKeyboardKeys", json!(*checked), window, cx);
                    }))
                    .into_any_element(),
            ));
        }
        if let Some(ov) = profile.get("isGamepadOverride").and_then(Value::as_bool) {
            body = body.child(theme::inspector_row(
                "游戏手柄覆盖",
                "禁用已分配给游戏手柄功能的按键录入键盘输入。",
                Some("/isGamepadOverride".into()),
                editor.highlight_path.as_deref() == Some("/isGamepadOverride"),
                Switch::new("kb-gamepad-override")
                    .checked(ov)
                    .small()
                    .on_click(cx.listener(|this, checked, window, cx| {
                        this.apply("/isGamepadOverride", json!(*checked), window, cx);
                    }))
                    .into_any_element(),
            ));
        }
        cards.push(
            theme::driver_panel(
                "游戏手柄输入自定义",
                None,
                None,
                None,
                body.into_any_element(),
            )
            .into_any_element(),
        );
    }

    cards
}

/// 渲染键盘「03 竞技辅助」完整区块（SNAP TAP / SNAP FLEX / 双键敲击优先 / 中断键）。
pub fn render_competitive_section(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let mut cards = Vec::new();

    if let Some(st) = profile.get("snapTap") {
        let on = st.get("isEnabled").and_then(Value::as_bool).unwrap_or(false);
        let pairs = st
            .get("keyList")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut list = div().flex().flex_col().gap_2();
        for (idx, pair) in pairs.iter().enumerate() {
            let k1 = pair.get("key1").and_then(Value::as_str).unwrap_or("");
            let k2 = pair.get("key2").and_then(Value::as_str).unwrap_or("");
            let mode = pair.get("mode").and_then(Value::as_str).unwrap_or("LAST_INPUT");
            let k1_ptr = format!("/snapTap/keyList/{idx}/key1");
            let k2_ptr = format!("/snapTap/keyList/{idx}/key2");
            let k1_el = editor.render_inline_or_value(
                &k1_ptr,
                schema::clean_key_name(k1),
                k1.to_owned(),
                px(56.),
                window,
                cx,
            );
            let k2_el = editor.render_inline_or_value(
                &k2_ptr,
                schema::clean_key_name(k2),
                k2.to_owned(),
                px(56.),
                window,
                cx,
            );
            let pairs_for_del = pairs.clone();
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .rounded(px(5.))
                    .border_1()
                    .border_color(rgb(theme::BORDER_SUBTLE))
                    .bg(rgb(theme::BG_CONTROL))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(k1_el)
                            .child(k2_el)
                            .child(
                                div()
                                    .px_2()
                                    .py(px(3.))
                                    .rounded(px(4.))
                                    .bg(rgb(theme::BG_PANEL_HEADER))
                                    .text_size(px(11.5))
                                    .text_color(rgb(theme::TEXT_SECONDARY))
                                    .child(schema::snap_tap_mode_label(mode).to_owned()),
                            ),
                    )
                    .child(
                        Button::new(format!("st-del-{idx}"))
                            .icon(IconName::Delete)
                            .xsmall()
                            .ghost()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                let mut next = pairs_for_del.clone();
                                if idx < next.len() {
                                    next.remove(idx);
                                    this.apply("/snapTap/keyList", Value::Array(next), window, cx);
                                }
                            })),
                    ),
            );
        }
        let pairs_for_add = pairs.clone();
        if pairs.len() < 4 {
            list = list.child(
                Button::new("st-add")
                    .icon(IconName::Plus)
                    .label("新增键对")
                    .xsmall()
                    .ghost()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let mut next = pairs_for_add.clone();
                        let next_id = next.len() + 1;
                        next.push(json!({
                            "id": next_id,
                            "key1": "KEY_A",
                            "key2": "KEY_D",
                            "mode": "LAST_INPUT"
                        }));
                        this.apply("/snapTap/keyList", Value::Array(next), window, cx);
                    })),
            );
        }
        cards.push(
            theme::driver_panel(
                "SNAP TAP",
                Some(
                    Switch::new("st-enable")
                        .checked(on)
                        .small()
                        .on_click(cx.listener(|this, checked, window, cx| {
                            this.apply("/snapTap/isEnabled", json!(*checked), window, cx);
                        }))
                        .into_any_element(),
                ),
                Some(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(theme::keycap_badge("FN", false))
                        .child(div().text_size(px(11.)).text_color(rgb(theme::TEXT_MUTED)).child("+"))
                        .child(theme::keycap_badge("L SHIFT", false))
                        .into_any_element(),
                ),
                Some("该功能可防止所选按键同时触发，并且后面按下的按键会覆盖前面按下的按键。最多可自定义四对独特的按键。".into()),
                list.into_any_element(),
            )
            .into_any_element(),
        );
    }

    if let Some(sf) = profile.get("singleKeySnapTap") {
        let on = sf.get("isEnabled").and_then(Value::as_bool).unwrap_or(false);
        let count = sf.get("keyList").and_then(Value::as_array).map_or(0, Vec::len);
        let sf_clone = sf.clone();
        cards.push(
            theme::driver_panel(
                "SNAP FLEX",
                Some(
                    Switch::new("sf-enable")
                        .checked(on)
                        .small()
                        .on_click(cx.listener(|this, checked, window, cx| {
                            this.apply("/singleKeySnapTap/isEnabled", json!(*checked), window, cx);
                        }))
                        .into_any_element(),
                ),
                None,
                Some("最多可指定四个按键在松开时执行特定操作。每个按键都会在断点（即按键松开时）激活其输出。".into()),
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .font_family("Cascadia Mono")
                            .text_size(px(11.5))
                            .text_color(rgb(theme::TEXT_SECONDARY))
                            .child(format!("已配置 {count} 个按键")),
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
                    )
                    .into_any_element(),
            )
            .into_any_element(),
        );
    }

    if let Some(dk) = profile.get("dualKeypressPriority") {
        let on = dk.get("isEnabled").and_then(Value::as_bool).unwrap_or(false);
        let keys = dk
            .get("keys")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let dk_clone = dk.clone();
        let display_keys = if keys.is_empty() {
            vec!["A".to_owned(), "S".to_owned(), "D".to_owned(), "W".to_owned()]
        } else {
            keys.iter()
                .map(|v| schema::clean_key_name(v.as_str().unwrap_or("")))
                .collect()
        };
        cards.push(
            theme::driver_panel(
                "双键敲击优先",
                Some(
                    Switch::new("dk-enable")
                        .checked(on)
                        .small()
                        .on_click(cx.listener(|this, checked, window, cx| {
                            this.apply("/dualKeypressPriority/isEnabled", json!(*checked), window, cx);
                        }))
                        .into_any_element(),
                ),
                None,
                Some("将一对选定的移动按键设置为保持激活状态，只有在释放最初按下的其中一个按键时才更新激活键对。".into()),
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when(keys.is_empty(), |r| r.opacity(0.45))
                            .children(display_keys.into_iter().map(|k| theme::keycap_badge(k, on))),
                    )
                    .child(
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
                    )
                    .into_any_element(),
            )
            .into_any_element(),
        );
    }

    if let Some(ik) = profile.get("interruptKey") {
        let on = ik.get("isEnabled").and_then(Value::as_bool).unwrap_or(false);
        let trigger = ik
            .get("interruptionKey")
            .and_then(Value::as_str)
            .unwrap_or("any");
        let trigger_el = editor.render_inline_or_value(
            "/interruptKey/interruptionKey",
            schema::clean_key_name(trigger),
            trigger.to_owned(),
            px(86.),
            window,
            cx,
        );
        cards.push(
            theme::driver_panel(
                "中断键配置",
                Some(
                    Switch::new("ik-enable")
                        .checked(on)
                        .small()
                        .on_click(cx.listener(|this, checked, window, cx| {
                            this.apply("/interruptKey/isEnabled", json!(*checked), window, cx);
                        }))
                        .into_any_element(),
                ),
                None,
                Some("配置可中断当前持续按键输出的触发键。".into()),
                theme::inspector_row(
                    "中断触发键",
                    "默认 any 表示任意键均可触发中断",
                    Some("/interruptKey/interruptionKey".into()),
                    editor.highlight_path.as_deref() == Some("/interruptKey/interruptionKey"),
                    trigger_el,
                )
                .into_any_element(),
            )
            .into_any_element(),
        );
    }

    div()
        .grid()
        .grid_cols(cards.len().clamp(1, 2) as u16)
        .gap_4()
        .children(cards)
        .into_any_element()
}
```

---

### Task 9: 实现跨设备灯光电源面板与通用元数据/扩展字段检查器

**Files:**
- Create: `src-gpui/src/panels/lighting_power.rs`
- Create: `src-gpui/src/panels/generic_fields.rs`

- [x] **Step 1: 创建 `src-gpui/src/panels/lighting_power.rs`（背光亮度、快速灯效 + `ColorPicker`、自动熄灯、无线低电量与休眠、指示灯）**

```rust
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px, rgb};
use gpui_component::{Sizable as _, color_picker::ColorPicker, switch::Switch};
use serde_json::{Value, json};

use crate::{editor::Editor, theme};

pub fn render(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let mut cards = Vec::new();

    let has_lighting = profile.get("brightness").is_some()
        || profile.get("quickEffects").is_some()
        || profile.get("switchOffLighting").is_some()
        || profile.get("indicatorLedStatus").is_some();

    if has_lighting {
        let mut body = div().flex().flex_col().gap_1();

        if let Some(br) = profile.get("brightness") {
            let enabled = br.get("isEnabled").and_then(Value::as_bool).unwrap_or(true);
            let val = br.get("value").and_then(Value::as_u64).unwrap_or(50);
            let dec = theme::stepper_button("br-dec", "−").on_click(cx.listener(
                move |this, _, window, cx| {
                    this.apply("/brightness/value", json!(val.saturating_sub(5)), window, cx);
                },
            ));
            let inc = theme::stepper_button("br-inc", "+").on_click(cx.listener(
                move |this, _, window, cx| {
                    this.apply("/brightness/value", json!((val + 5).min(100)), window, cx);
                },
            ));
            let center = editor.render_inline_or_value(
                "/brightness/value",
                format!("{val}%"),
                val.to_string(),
                px(60.),
                window,
                cx,
            );
            let right = div()
                .flex()
                .items_center()
                .gap_2()
                .child(theme::stepper_shell(dec.into_any_element(), center, inc.into_any_element()))
                .child(
                    Switch::new("br-enable")
                        .checked(enabled)
                        .small()
                        .on_click(cx.listener(|this, checked, window, cx| {
                            this.apply("/brightness/isEnabled", json!(*checked), window, cx);
                        })),
                );
            body = body.child(theme::inspector_row(
                "背光亮度",
                "整体设备灯效亮度（0% – 100%）",
                Some("/brightness".into()),
                editor.highlight_path.as_deref() == Some("/brightness"),
                right.into_any_element(),
            ));
        }

        if let Some(qe) = profile.get("quickEffects") {
            if let Some(id) = qe.get("selectedEffectId").and_then(Value::as_u64) {
                let id_el = editor.render_inline_or_value(
                    "/quickEffects/selectedEffectId",
                    format!("预设 #{id}"),
                    id.to_string(),
                    px(80.),
                    window,
                    cx,
                );
                body = body.child(theme::inspector_row(
                    "快速灯效模式",
                    "Chroma 快速效果预设编号（保留原始整数）",
                    Some("/quickEffects/selectedEffectId".into()),
                    editor.highlight_path.as_deref() == Some("/quickEffects/selectedEffectId"),
                    id_el,
                ));
            }
            if let Some(color_hex) = qe
                .pointer("/selectedEffectSetting/color1")
                .and_then(Value::as_str)
            {
                let picker_el = if let Some(picker_state) = &editor.color_picker {
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(ColorPicker::new(picker_state).small())
                        .child(
                            div()
                                .font_family("Cascadia Mono")
                                .text_size(px(11.5))
                                .text_color(rgb(theme::TEXT_SECONDARY))
                                .child(color_hex.to_owned()),
                        )
                        .into_any_element()
                } else {
                    editor.render_inline_or_value(
                        "/quickEffects/selectedEffectSetting/color1",
                        color_hex.to_owned(),
                        color_hex.to_owned(),
                        px(90.),
                        window,
                        cx,
                    )
                };
                body = body.child(theme::inspector_row(
                    "主灯光颜色",
                    "快速灯效主色 HEX，点击色块选取颜色",
                    Some("/quickEffects/selectedEffectSetting/color1".into()),
                    editor.highlight_path.as_deref()
                        == Some("/quickEffects/selectedEffectSetting/color1"),
                    picker_el,
                ));
            }
        }

        if let Some(off) = profile.get("switchOffLighting") {
            if let Some(disp) = off.get("isDisplayOn").and_then(Value::as_bool) {
                body = body.child(theme::inspector_row(
                    "显示器息屏时关闭灯光",
                    "系统关闭屏幕显示时自动熄灭设备背光",
                    Some("/switchOffLighting/isDisplayOn".into()),
                    editor.highlight_path.as_deref() == Some("/switchOffLighting/isDisplayOn"),
                    Switch::new("light-off-disp")
                        .checked(disp)
                        .small()
                        .on_click(cx.listener(|this, checked, window, cx| {
                            this.apply("/switchOffLighting/isDisplayOn", json!(*checked), window, cx);
                        }))
                        .into_any_element(),
                ));
            }
            if let Some(idle_en) = off.get("isIdleEnabled").and_then(Value::as_bool) {
                let mins = off.get("idleMinutes").and_then(Value::as_u64).unwrap_or(1);
                let dec = theme::stepper_button("idle-min-dec", "−").on_click(cx.listener(
                    move |this, _, window, cx| {
                        this.apply("/switchOffLighting/idleMinutes", json!(mins.saturating_sub(1).max(1)), window, cx);
                    },
                ));
                let inc = theme::stepper_button("idle-min-inc", "+").on_click(cx.listener(
                    move |this, _, window, cx| {
                        this.apply("/switchOffLighting/idleMinutes", json!((mins + 1).min(60)), window, cx);
                    },
                ));
                let center = editor.render_inline_or_value(
                    "/switchOffLighting/idleMinutes",
                    format!("{mins} 分钟"),
                    mins.to_string(),
                    px(68.),
                    window,
                    cx,
                );
                let right = div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(theme::stepper_shell(dec.into_any_element(), center, inc.into_any_element()))
                    .child(
                        Switch::new("light-off-idle")
                            .checked(idle_en)
                            .small()
                            .on_click(cx.listener(|this, checked, window, cx| {
                                this.apply("/switchOffLighting/isIdleEnabled", json!(*checked), window, cx);
                            })),
                    );
                body = body.child(theme::inspector_row(
                    "闲置自动熄灯",
                    "超过指定分钟无操作后自动关闭背光",
                    Some("/switchOffLighting/idleMinutes".into()),
                    editor.highlight_path.as_deref() == Some("/switchOffLighting/idleMinutes"),
                    right.into_any_element(),
                ));
            }
        }

        if let Some(led) = profile.get("indicatorLedStatus").and_then(Value::as_u64) {
            let led_el = editor.render_inline_or_value(
                "/indicatorLedStatus",
                format!("模式 #{led}"),
                led.to_string(),
                px(80.),
                window,
                cx,
            );
            body = body.child(theme::inspector_row(
                "状态指示灯模式",
                "鼠标 LED 状态指示逻辑编号",
                Some("/indicatorLedStatus".into()),
                editor.highlight_path.as_deref() == Some("/indicatorLedStatus"),
                led_el,
            ));
        }

        cards.push(
            theme::driver_panel("灯光与指示灯", None, None, None, body.into_any_element())
                .into_any_element(),
        );
    }

    let has_power = profile.get("lowPowerMode").is_some() || profile.get("powerSavingValue").is_some();
    if has_power {
        let mut body = div().flex().flex_col().gap_1();
        if let Some(lp) = profile.get("lowPowerMode").and_then(Value::as_u64) {
            let dec = theme::stepper_button("lp-dec", "−").on_click(cx.listener(
                move |this, _, window, cx| {
                    this.apply("/lowPowerMode", json!(lp.saturating_sub(5).max(5)), window, cx);
                },
            ));
            let inc = theme::stepper_button("lp-inc", "+").on_click(cx.listener(
                move |this, _, window, cx| {
                    this.apply("/lowPowerMode", json!((lp + 5).min(100)), window, cx);
                },
            ));
            let center = editor.render_inline_or_value(
                "/lowPowerMode",
                format!("{lp}%"),
                lp.to_string(),
                px(60.),
                window,
                cx,
            );
            body = body.child(theme::inspector_row(
                "低电量省电阈值",
                "无线电量低于该百分比时自动切换至省电模式",
                Some("/lowPowerMode".into()),
                editor.highlight_path.as_deref() == Some("/lowPowerMode"),
                theme::stepper_shell(dec.into_any_element(), center, inc.into_any_element())
                    .into_any_element(),
            ));
        }
        if let Some(ps) = profile.get("powerSavingValue").and_then(Value::as_u64) {
            let dec = theme::stepper_button("ps-dec", "−").on_click(cx.listener(
                move |this, _, window, cx| {
                    this.apply("/powerSavingValue", json!(ps.saturating_sub(1).max(1)), window, cx);
                },
            ));
            let inc = theme::stepper_button("ps-inc", "+").on_click(cx.listener(
                move |this, _, window, cx| {
                    this.apply("/powerSavingValue", json!((ps + 1).min(60)), window, cx);
                },
            ));
            let center = editor.render_inline_or_value(
                "/powerSavingValue",
                format!("{ps} 分钟"),
                ps.to_string(),
                px(68.),
                window,
                cx,
            );
            body = body.child(theme::inspector_row(
                "无线闲置休眠",
                "无操作后自动进入无线睡眠的等待时长",
                Some("/powerSavingValue".into()),
                editor.highlight_path.as_deref() == Some("/powerSavingValue"),
                theme::stepper_shell(dec.into_any_element(), center, inc.into_any_element())
                    .into_any_element(),
            ));
        }
        cards.push(
            theme::driver_panel("无线电源管理", None, None, None, body.into_any_element())
                .into_any_element(),
        );
    }

    div()
        .grid()
        .grid_cols(cards.len().clamp(1, 2) as u16)
        .gap_4()
        .children(cards)
        .into_any_element()
}
```

- [x] **Step 2: 创建 `src-gpui/src/panels/generic_fields.rs`（配置元数据 + 全部扩展/未知字段无损检查器）**

```rust
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px, rgb};
use gpui_component::{
    Sizable as _,
    button::{Button, ButtonVariants as _},
    switch::Switch,
};
use serde_json::{Value, json};

use crate::{device::DeviceKind, editor::Editor, panels::drawers, schema, theme};

/// 渲染元数据（name / guid）及所有未由专属驱动面板渲染的扩展/未知字段，保证 100% 无损可见与可编辑。
pub fn render_metadata_and_extra(
    editor: &mut Editor,
    kind: DeviceKind,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let mut rows = Vec::new();
    for key in ["name", "guid"] {
        if let Some(val) = profile.get(key) {
            let ptr = schema::child_path("", key);
            rows.push(render_generic_row(editor, key, val, &ptr, window, cx));
        }
    }
    for key in crate::device::extra_top_keys(kind, profile) {
        if let Some(val) = profile.get(&key) {
            let ptr = schema::child_path("", &key);
            rows.push(render_generic_row(editor, &key, val, &ptr, window, cx));
        }
    }

    theme::driver_panel(
        "配置元数据与保留字段",
        None,
        None,
        Some("保留全部未知与未归类字段，点击值可内联编辑或打开右侧 JSON 抽屉无损修改。".into()),
        div().flex().flex_col().gap_1().children(rows).into_any_element(),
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
        div().flex().flex_col().gap_1().children(rows).into_any_element(),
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
    let highlighted = editor.highlight_path.as_deref() == Some(pointer);

    let control: AnyElement = match value {
        Value::Bool(enabled) => {
            let target = pointer.to_owned();
            Switch::new(format!("gen-sw-{pointer}"))
                .checked(*enabled)
                .small()
                .on_click(cx.listener(move |this, checked, window, cx| {
                    this.apply(&target, json!(*checked), window, cx);
                }))
                .into_any_element()
        }
        Value::Object(_) | Value::Array(_) => {
            let summary = schema::format_preview(pointer, key, value);
            let title_clone = title.clone();
            let ptr_clone = pointer.to_owned();
            let val_clone = value.clone();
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
                            drawers::open_json_editor_sheet(
                                this,
                                title_clone.clone(),
                                ptr_clone.clone(),
                                &val_clone,
                                window,
                                cx,
                            );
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

    theme::inspector_row(
        title,
        meta.description,
        Some(pointer.to_owned().into()),
        highlighted,
        control,
    )
    .into_any_element()
}
```

---

### Task 10: 装配顶层 `Editor`、平滑锚点滚动、删除旧模块并完成全量验证

**Files:**
- Modify: `src-gpui/src/editor.rs`
- Delete: `src-gpui/src/field.rs`
- Delete: `src-gpui/src/input.rs`
- Modify: `README.md`（同步说明已升级为 `gpui-component` 暗黑硬件工作台与多设备自适应）

- [x] **Step 1: 重写 `src-gpui/src/editor.rs` 编排全览式硬件仪表台、内联输入、`Slider`/`ColorPicker` 同步、平滑锚点滚动与文件保护**

```rust
use std::{cell::Cell, path::PathBuf, rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, Context, Entity, ExternalPaths, FocusHandle, Focusable, InteractiveElement,
    IntoElement, KeyBinding, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement,
    PathPromptOptions, Pixels, Point, Render, ScrollHandle, SharedString, Styled, Subscription,
    Window, actions, div, ease_out_quint, point, prelude::FluentBuilder as _, px, rgb,
};
use gpui_component::{
    Sizable as _,
    color_picker::{ColorPickerEvent, ColorPickerState},
    input::{Input, InputEvent, InputState},
    notification::NotificationType,
    scroll::ScrollableElement as _,
    slider::{SliderEvent, SliderState, SliderValue},
};
use serde_json::{Value, json};
use synapse4_core::{CurvePoint, spline};

use crate::{
    chart::{self, CURVE_PATH, MODE_CUSTOM, Plot},
    device::{self, DeckSection, DeviceKind, SectionId},
    document::{self, Document},
    panels::{
        chrome, drawers, empty, generic_fields, keyboard_competitive, keyboard_magnetic,
        keyboard_visual, lighting_power, mouse_curve, mouse_sensor,
    },
    schema, theme,
};

actions!(
    editor,
    [
        Open,
        Save,
        Export,
        Undo,
        Redo,
        Find,
        Cancel,
        RemovePoint,
        NextFocus,
        PreviousFocus
    ]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-o", Open, Some("Editor")),
        KeyBinding::new("ctrl-s", Save, Some("Editor")),
        KeyBinding::new("ctrl-shift-s", Export, Some("Editor")),
        KeyBinding::new("ctrl-z", Undo, Some("Editor")),
        KeyBinding::new("ctrl-y", Redo, Some("Editor")),
        KeyBinding::new("ctrl-shift-z", Redo, Some("Editor")),
        KeyBinding::new("ctrl-k", Find, Some("Editor")),
        KeyBinding::new("escape", Cancel, Some("Editor")),
        KeyBinding::new("delete", RemovePoint, Some("Editor && !Input")),
        KeyBinding::new("tab", NextFocus, Some("Editor")),
        KeyBinding::new("shift-tab", PreviousFocus, Some("Editor")),
    ]);
}

#[derive(Clone)]
pub enum ReplaceAction {
    Open(PathBuf),
    Close,
}

pub(crate) struct Drag {
    pub index: usize,
    pub cursor: Point<Pixels>,
    pub original: CurvePoint,
    pub preview: Vec<CurvePoint>,
    pub plot: Plot,
}

pub(crate) struct InlineEdit {
    pub path: String,
    pub input: Entity<InputState>,
    pub _sub: Subscription,
}

pub struct Editor {
    pub(crate) document: Option<Document>,
    focus: FocusHandle,
    pub(crate) scroll: ScrollHandle,
    pub(crate) active_section: SectionId,
    pub(crate) highlight_path: Option<String>,
    pub(crate) curve_expanded: bool,
    pub(crate) kb_hypershift: bool,
    pub(crate) kb_selected_key: Option<String>,
    pub(crate) selected_point: Option<usize>,
    pub(crate) hover_point: Option<usize>,
    pub(crate) plot: Rc<Cell<Option<Plot>>>,
    pub(crate) drag: Option<Drag>,
    pub(crate) inline_edit: Option<InlineEdit>,
    pub(crate) color_picker: Option<Entity<ColorPickerState>>,
    _color_sub: Option<Subscription>,
    pub(crate) rt_slider: Option<Entity<SliderState>>,
    _rt_sub: Option<Subscription>,
    busy: bool,
    scroll_epoch: u64,
}

impl Editor {
    pub fn new(path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut editor = Self {
            document: None,
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            active_section: SectionId::MetadataAndExtra,
            highlight_path: None,
            curve_expanded: false,
            kb_hypershift: false,
            kb_selected_key: None,
            selected_point: None,
            hover_point: None,
            plot: Rc::new(Cell::new(None)),
            drag: None,
            inline_edit: None,
            color_picker: None,
            _color_sub: None,
            rt_slider: None,
            _rt_sub: None,
            busy: false,
            scroll_epoch: 0,
        };
        if let Some(path) = path {
            editor.load(path, window, cx);
        }
        editor
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    pub(crate) fn profile(&self) -> Option<&Value> {
        self.document.as_ref()?.profile().map(|p| &p.data)
    }

    pub(crate) fn curve(&self) -> Option<&Value> {
        self.profile()?.pointer(CURVE_PATH)
    }

    pub(crate) fn dirty(&self) -> bool {
        self.document.as_ref().is_some_and(Document::dirty)
    }

    pub(crate) fn device_kind(&self) -> DeviceKind {
        match (self.document.as_ref(), self.profile()) {
            (Some(doc), Some(profile)) => device::detect_device_kind(&doc.current.category, profile),
            _ => DeviceKind::Generic,
        }
    }

    pub(crate) fn sections(&self) -> Vec<DeckSection> {
        let Some(profile) = self.profile() else {
            return Vec::new();
        };
        device::build_sections(self.device_kind(), profile)
    }

    pub(crate) fn notify(
        &self,
        kind: NotificationType,
        message: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        drawers::push_toast(kind, message, window, cx);
    }

    fn load(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        match Document::open(path) {
            Ok(doc) => {
                self.document = Some(doc);
                self.scroll = ScrollHandle::new();
                self.reset_view_state(window, cx);
                self.notify(NotificationType::Success, "配置已加载", window, cx);
            }
            Err(error) => self.notify(NotificationType::Error, error, window, cx),
        }
        cx.notify();
    }

    fn reset_view_state(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.drag = None;
        self.plot.set(None);
        self.selected_point = None;
        self.hover_point = None;
        self.highlight_path = None;
        self.inline_edit = None;
        self.kb_hypershift = false;
        self.kb_selected_key = self
            .profile()
            .and_then(|p| p.get("mappings"))
            .and_then(Value::as_array)
            .and_then(|arr| {
                arr.iter()
                    .find(|item| !item.get("isHyperShift").and_then(Value::as_bool).unwrap_or(false))
                    .or_else(|| arr.first())
            })
            .and_then(|item| item.get("inputID"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        if let Some(first) = self.sections().first() {
            self.active_section = first.id;
        }
        self.sync_widget_states(window, cx);
    }

    /// 同步 `ColorPickerState`（快速灯效主色）与 `SliderState`（键盘单键 Rapid Trigger 灵敏度）。
    pub(crate) fn sync_widget_states(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // 1. 灯光主色 ColorPicker
        if let Some(hex) = self
            .profile()
            .and_then(|p| p.pointer("/quickEffects/selectedEffectSetting/color1"))
            .and_then(Value::as_str)
        {
            let hsla = theme::parse_hex_color(hex).unwrap_or_else(|| theme::hsla_hex(theme::RAZER_GREEN));
            if let Some(picker) = &self.color_picker {
                picker.update(cx, |s, cx| s.set_value(hsla, window, cx));
            } else {
                let picker = cx.new(|cx| ColorPickerState::new(window, cx).default_value(hsla));
                let sub = cx.subscribe_in(&picker, window, |this, _, event, window, cx| {
                    if let ColorPickerEvent::Change(Some(color)) = event {
                        let next_hex = theme::format_hsla_hex(*color);
                        this.apply(
                            "/quickEffects/selectedEffectSetting/color1",
                            json!(next_hex),
                            window,
                            cx,
                        );
                    }
                });
                self.color_picker = Some(picker);
                self._color_sub = Some(sub);
            }
        } else {
            self.color_picker = None;
            self._color_sub = None;
        }

        // 2. 键盘当前选中单键 Rapid Trigger Slider（0.1–1.0 mm，步进 0.1）
        let rt_val = self.profile().and_then(|p| {
            let key = self.kb_selected_key.as_deref()?;
            let (e_idx, s_idx) = keyboard_visual::locate_key_mapping(p, key, self.kb_hypershift)?;
            let raw = p
                .pointer(&format!(
                    "/mappings/{e_idx}/mapping/{s_idx}/rapidTrigger/makeSensitivity"
                ))?
                .as_f64()?;
            Some(schema::rapid_trigger_to_mm(raw) as f32)
        });
        if let Some(mm) = rt_val {
            if let Some(slider) = &self.rt_slider {
                slider.update(cx, |s, cx| s.set_value(SliderValue::Single(mm), window, cx));
            } else {
                let slider = cx.new(|_| {
                    SliderState::new()
                        .min(0.1)
                        .max(1.0)
                        .step(0.1)
                        .default_value(mm)
                });
                let sub = cx.subscribe_in(&slider, window, |this, _, event, window, cx| {
                    if let SliderEvent::Release(val) | SliderEvent::Change(val) = event {
                        let mm = f64::from(val.start());
                        if let Some((e_idx, s_idx)) = this.profile().and_then(|p| {
                            let key = this.kb_selected_key.as_deref()?;
                            keyboard_visual::locate_key_mapping(p, key, this.kb_hypershift)
                        }) {
                            let ptr = format!(
                                "/mappings/{e_idx}/mapping/{s_idx}/rapidTrigger/makeSensitivity"
                            );
                            let raw = schema::mm_to_rapid_trigger(mm);
                            if this
                                .profile()
                                .and_then(|p| p.pointer(&ptr))
                                .and_then(Value::as_u64)
                                != Some(raw)
                            {
                                this.apply(&ptr, json!(raw), window, cx);
                            }
                        }
                    }
                });
                self.rt_slider = Some(slider);
                self._rt_sub = Some(sub);
            }
        } else {
            self.rt_slider = None;
            self._rt_sub = None;
        }
    }

    pub(crate) fn select_profile(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if let Some(doc) = self.document.as_mut()
            && index < doc.current.profiles.len()
            && doc.selected != index
        {
            doc.selected = index;
            self.scroll = ScrollHandle::new();
            self.reset_view_state(window, cx);
            cx.notify();
        }
    }

    pub(crate) fn open_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("打开 Synapse 4 配置".into()),
        });
        cx.spawn_in(window, async move |editor, window| {
            let chosen = picker.await;
            let _ = editor.update_in(window, |editor, window, cx| {
                editor.busy = false;
                match chosen {
                    Ok(Ok(Some(paths))) => {
                        if let Some(path) = paths.into_iter().next() {
                            editor.request_open(path, window, cx);
                        }
                    }
                    Ok(Ok(None)) => {}
                    Ok(Err(error)) => {
                        editor.notify(NotificationType::Error, format!("无法选择文件：{error}"), window, cx)
                    }
                    Err(error) => {
                        editor.notify(NotificationType::Error, format!("文件选择已中断：{error}"), window, cx)
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn request_open(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if !document::supported(&path) {
            self.notify(NotificationType::Error, "请选择 .synapse4 或 .json 配置文件", window, cx);
        } else if self.dirty() {
            drawers::open_unsaved_dialog(cx.entity().downgrade(), ReplaceAction::Open(path), window, cx);
        } else {
            self.load(path, window, cx);
        }
    }

    pub fn should_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.busy {
            return false;
        }
        if self.dirty() {
            drawers::open_unsaved_dialog(cx.entity().downgrade(), ReplaceAction::Close, window, cx);
            false
        } else {
            true
        }
    }

    pub(crate) fn execute_replace(
        &mut self,
        replace: ReplaceAction,
        save_first: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if save_first {
            let Some(path) = self.document.as_ref().map(|d| d.path.clone()) else {
                return;
            };
            if let Err(err) = self
                .document
                .as_mut()
                .expect("doc checked")
                .write(&path, true)
            {
                self.notify(NotificationType::Error, err, window, cx);
                return;
            }
        }
        match replace {
            ReplaceAction::Open(path) => self.load(path, window, cx),
            ReplaceAction::Close => window.remove_window(),
        }
    }

    pub(crate) fn save(&mut self, export: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(document) = self.document.as_ref() else {
            return;
        };
        if !export {
            self.write(document.path.clone(), true, window, cx);
            return;
        }
        let suggested = document.path.with_extension("synapse4");
        let directory = document
            .path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(std::path::Path::to_path_buf)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| ".".into());
        let picker = cx.prompt_for_new_path(
            &directory,
            suggested.file_name().and_then(|n| n.to_str()),
        );
        self.busy = true;
        cx.spawn_in(window, async move |editor, window| {
            let chosen = picker.await;
            let _ = editor.update_in(window, |editor, window, cx| {
                editor.busy = false;
                match chosen {
                    Ok(Ok(Some(mut path))) => {
                        if !path
                            .extension()
                            .is_some_and(|e| e.eq_ignore_ascii_case("synapse4"))
                        {
                            let mut name = path.into_os_string();
                            name.push(".synapse4");
                            path = name.into();
                        }
                        let source = &editor.document.as_ref().unwrap().path;
                        let same = path == *source
                            || match (path.canonicalize(), source.canonicalize()) {
                                (Ok(p), Ok(s)) => p == s,
                                _ => false,
                            };
                        editor.write(path, same, window, cx);
                    }
                    Ok(Ok(None)) => {}
                    Ok(Err(err)) => {
                        editor.notify(NotificationType::Error, format!("无法选择导出位置：{err}"), window, cx)
                    }
                    Err(err) => {
                        editor.notify(NotificationType::Error, format!("导出选择已中断：{err}"), window, cx)
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn write(&mut self, path: PathBuf, source: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.document.as_mut() else {
            return;
        };
        match document.write(&path, source) {
            Ok(()) => self.notify(
                NotificationType::Success,
                format!(
                    "{} {}（已重算 MD5）",
                    if source { "已保存" } else { "已导出" },
                    path.display()
                ),
                window,
                cx,
            ),
            Err(error) => self.notify(NotificationType::Error, error, window, cx),
        }
        cx.notify();
    }

    pub(crate) fn apply(
        &mut self,
        path: &str,
        value: Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        if let Some(document) = &mut self.document
            && let Some(profile) = document.profile()
        {
            let mut data = profile.data.clone();
            if let Some(target) = data.pointer_mut(path) {
                *target = value;
                document.replace_profile(data);
                self.sync_widget_states(window, cx);
                cx.notify();
            }
        }
    }

    pub(crate) fn apply_curve(
        &mut self,
        result: Result<Value, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(value) => self.apply(CURVE_PATH, value, window, cx),
            Err(error) => self.notify(NotificationType::Error, error, window, cx),
        }
    }

    pub(crate) fn apply_point(
        &mut self,
        index: usize,
        point: CurvePoint,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let curve = self.curve().ok_or("动态灵敏度配置已不存在")?;
        let mut items = chart::items(curve);
        let item = items.get_mut(index).ok_or("控制点已不存在")?;
        item["x"] = json!(point.x);
        item["y"] = json!(point.y);
        let value = chart::recompile(curve, items)?;
        self.apply(CURVE_PATH, value, window, cx);
        Ok(())
    }

    pub(crate) fn add_point(&mut self, point: CurvePoint, window: &mut Window, cx: &mut Context<Self>) {
        let Some(curve) = self.curve() else {
            return;
        };
        let points = chart::points(curve);
        if chart::mode(curve) != MODE_CUSTOM || !(2..8).contains(&points.len()) {
            return;
        }
        let x = spline::round2(point.x).clamp(0.01, 350.);
        let index = points.partition_point(|other| other.x < x).max(1);
        let min = (points[index - 1].x * 100.).floor() / 100. + 0.01;
        let max = points
            .get(index)
            .map_or(350., |p| (p.x * 100.).ceil() / 100. - 0.01);
        if min > max {
            return;
        }
        let mut items = chart::items(curve);
        items.insert(
            index,
            json!({ "x": spline::round2(x.clamp(min, max)), "y": spline::round2(point.y).clamp(0.1, 5.) }),
        );
        self.apply_curve(chart::recompile(curve, items), window, cx);
        self.selected_point = Some(index);
    }

    pub(crate) fn remove_point(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(curve) = self.curve() else {
            return;
        };
        let Some(index) = self.selected_point else {
            return;
        };
        let mut items = chart::items(curve);
        if chart::mode(curve) != MODE_CUSTOM
            || index == 0
            || index >= items.len()
            || items.len() <= 2
        {
            return;
        }
        items.remove(index);
        self.apply_curve(chart::recompile(curve, items), window, cx);
        self.selected_point = None;
        self.hover_point = None;
    }

    pub(crate) fn history(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if let Some(document) = &mut self.document {
            let before = document.selected;
            document.history(redo);
            self.inline_edit = None;
            self.selected_point = None;
            self.hover_point = None;
            self.drag = None;
            if before != document.selected {
                self.reset_view_state(window, cx);
            } else {
                self.sync_widget_states(window, cx);
            }
            cx.notify();
        }
    }

    /// 内联数值/文本编辑：点击展示值切换为 `gpui-component::Input`，回车或失焦自动校验写回。
    pub(crate) fn start_inline_edit(
        &mut self,
        path: String,
        initial: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = cx.new(|cx| InputState::new(window, cx).default_value(initial));
        input.update(cx, |s, cx| s.focus(window, cx));
        let sub = cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } | InputEvent::Blur => {
                this.commit_inline_edit(window, cx);
            }
            _ => {}
        });
        self.inline_edit = Some(InlineEdit {
            path,
            input,
            _sub: sub,
        });
        cx.notify();
    }

    pub(crate) fn cancel_inline_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.inline_edit.take().is_some() {
            self.focus(window, cx);
            cx.notify();
        }
    }

    pub(crate) fn commit_inline_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = self.inline_edit.take() else {
            return;
        };
        let raw = edit.input.read(cx).value().to_string();
        let path = edit.path;

        // 特例：修改动态曲线控制点 X/Y 时同步重算 250 点 LUT
        if let Some(rest) = path.strip_prefix("/dynamicSensitivity/points/") {
            let mut parts = rest.split('/');
            if let (Some(idx_s), Some(axis)) = (parts.next(), parts.next())
                && let Ok(idx) = idx_s.parse::<usize>()
                && let Ok(num) = raw.trim().parse::<f64>()
                && num.is_finite()
                && let Some(curve) = self.curve()
            {
                let pts = chart::points(curve);
                if let Some(&old) = pts.get(idx) {
                    let target = if axis == "x" {
                        CurvePoint { x: num, y: old.y }
                    } else {
                        CurvePoint { x: old.x, y: num }
                    };
                    if let Some(clamped) = chart::moved(&pts, idx, target) {
                        if let Err(err) = self.apply_point(idx, clamped, window, cx) {
                            self.notify(NotificationType::Error, err, window, cx);
                        }
                    }
                }
            }
            cx.notify();
            return;
        }

        let Some(old) = self.profile().and_then(|p| p.pointer(&path)).cloned() else {
            return;
        };
        let parsed = if old.is_string() {
            Ok(Value::String(raw))
        } else {
            serde_json::from_str::<Value>(raw.trim())
                .map_err(|err| format!("输入无效：{err}"))
                .and_then(|v| {
                    if old.is_number() && !v.is_number() {
                        Err("请输入有效数字".into())
                    } else {
                        Ok(v)
                    }
                })
        };
        match parsed {
            Ok(val) => self.apply(&path, val, window, cx),
            Err(err) => self.notify(NotificationType::Error, err, window, cx),
        }
        cx.notify();
    }

    pub(crate) fn render_inline_or_value(
        &mut self,
        path: &str,
        display: String,
        raw_initial: String,
        width: Pixels,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let Some(edit) = &self.inline_edit
            && edit.path == path
        {
            return div()
                .w(width)
                .child(Input::new(&edit.input).xsmall())
                .into_any_element();
        }
        let target_path = path.to_owned();
        div()
            .id(format!("inline-val-{path}"))
            .flex()
            .items_center()
            .justify_center()
            .min_w(width)
            .h(px(26.))
            .px_2()
            .rounded(px(4.))
            .bg(rgb(theme::BG_CONTROL))
            .border_1()
            .border_color(rgb(theme::BORDER_STRONG))
            .font_family("Cascadia Mono")
            .text_size(px(11.5))
            .text_color(rgb(theme::TEXT_PRIMARY))
            .cursor_pointer()
            .hover(|s| s.border_color(rgb(theme::RAZER_GREEN)))
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.start_inline_edit(target_path.clone(), raw_initial.clone(), window, cx);
            }))
            .child(display)
            .into_any_element()
    }

    /// 顶部粘性锚点平滑滚动（220ms ease_out_quint，尊重 Reduce Motion）。
    pub(crate) fn jump_to_section(
        &mut self,
        section_idx: usize,
        id: SectionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_section = id;
        let current = self.scroll.offset();
        let target_y = if let Some(bounds) = self.scroll.bounds_for_item(section_idx) {
            let max_y = f32::from(self.scroll.max_offset().height).max(0.0);
            -(f32::from(bounds.origin.y) - 12.0).clamp(0.0, max_y)
        } else {
            self.scroll.scroll_to_item(section_idx);
            cx.notify();
            return;
        };

        if cx.reduce_motion() {
            self.scroll.set_offset(point(current.x, px(target_y)));
            cx.notify();
            return;
        }

        self.scroll_epoch = self.scroll_epoch.wrapping_add(1);
        let epoch = self.scroll_epoch;
        let start_y = f32::from(current.y);
        let x = current.x;
        let steps: u32 = 14;
        let easing = ease_out_quint();
        let timer = cx.background_executor().clone();
        cx.spawn_in(window, async move |editor, window| {
            for step in 1..=steps {
                timer.timer(Duration::from_millis(16)).await;
                let t = easing(step as f32 / steps as f32);
                let y = start_y + (target_y - start_y) * t;
                let keep_going = editor
                    .update_in(window, |ed, _, cx| {
                        if ed.scroll_epoch != epoch {
                            return false;
                        }
                        ed.scroll.set_offset(point(x, px(y)));
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    /// 全局搜索点击后：跳转到对应区块并脉冲高亮目标字段。
    pub(crate) fn jump_to_pointer(
        &mut self,
        top_key: &str,
        pointer: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(profile) = self.profile() else {
            return;
        };
        let target_sec = device::section_for_top_key(self.device_kind(), top_key, profile);
        let sections = self.sections();
        if let Some(idx) = sections.iter().position(|s| s.id == target_sec) {
            self.jump_to_section(idx, target_sec, window, cx);
        }
        self.highlight_path = Some(pointer.clone());
        let timer = cx.background_executor().clone();
        cx.spawn_in(window, async move |editor, window| {
            timer.timer(Duration::from_millis(1600)).await;
            let _ = editor.update_in(window, |ed, _, cx| {
                if ed.highlight_path.as_deref() == Some(pointer.as_str()) {
                    ed.highlight_path = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn chart_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        let (Some(plot), Some(curve)) = (self.plot.get(), self.curve()) else {
            return;
        };
        if chart::mode(curve) != MODE_CUSTOM {
            return;
        }
        let points = chart::points(curve);
        let found = plot.hit(&points, event.position);
        self.focus(window, cx);
        self.selected_point = found;
        if let Some(index) = found {
            self.drag = Some(Drag {
                index,
                cursor: event.position,
                original: points[index],
                preview: points,
                plot,
            });
        } else if event.click_count == 2 && plot.bounds.contains(&event.position) {
            self.add_point(plot.sample(event.position), window, cx);
        }
        cx.notify();
    }

    pub(crate) fn chart_move(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(drag) = &mut self.drag {
            let offset = event.position - drag.cursor;
            if f32::from(offset.x).abs().max(f32::from(offset.y).abs()) < 3.
                && drag.preview[drag.index] == drag.original
            {
                return;
            }
            let delta = drag.plot.sample(drag.plot.screen(drag.original) + offset);
            if let Some(next) = chart::moved(&drag.preview, drag.index, delta) {
                drag.preview[drag.index] = next;
                self.hover_point = Some(drag.index);
                cx.notify();
            }
        } else if let (Some(plot), Some(curve)) = (self.plot.get(), self.curve()) {
            let hover = plot.hit(&chart::points(curve), event.position);
            if self.hover_point != hover {
                self.hover_point = hover;
                cx.notify();
            }
        }
    }

    pub(crate) fn chart_up(
        &mut self,
        _event: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        let point = drag.preview[drag.index];
        if point != drag.original {
            if let Err(error) = self.apply_point(drag.index, point, window, cx) {
                self.notify(NotificationType::Error, error, window, cx);
            }
        } else {
            self.curve_expanded = true;
        }
        cx.notify();
    }

    fn render_section_body(
        &mut self,
        section: &DeckSection,
        kind: DeviceKind,
        profile: &Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match section.id {
            SectionId::MouseSensor => mouse_sensor::render(self, profile, window, cx),
            SectionId::MouseCurve => mouse_curve::render(self, profile, window, cx),
            SectionId::MouseBindings => {
                let mut rows = Vec::new();
                for k in device::MOUSE_BINDING_KEYS {
                    if let Some(v) = profile.get(*k) {
                        rows.push(generic_fields::render_generic_row(
                            self,
                            k,
                            v,
                            &schema::child_path("", k),
                            window,
                            cx,
                        ));
                    }
                }
                theme::driver_panel(
                    "按键与侧键映射",
                    None,
                    None,
                    None,
                    div().flex().flex_col().gap_1().children(rows).into_any_element(),
                )
                .into_any_element()
            }
            SectionId::KeyboardCustom => {
                let mut col = div().flex().flex_col().gap_4();
                if device::has_keyboard_key_mappings(profile) {
                    col = col.child(keyboard_visual::render(self, profile, window, cx));
                }
                let left_cards = keyboard_competitive::render_gaming_and_gamepad(self, profile, window, cx);
                let right_cards = keyboard_magnetic::render_polling_and_deadzone(self, profile, window, cx);
                if !left_cards.is_empty() || !right_cards.is_empty() {
                    col = col.child(
                        div()
                            .grid()
                            .grid_cols(2)
                            .gap_4()
                            .child(div().flex().flex_col().gap_4().children(left_cards))
                            .child(div().flex().flex_col().gap_4().children(right_cards)),
                    );
                }
                col.into_any_element()
            }
            SectionId::KeyboardTrigger => {
                keyboard_magnetic::render_trigger_section(self, profile, window, cx)
            }
            SectionId::KeyboardCompetitive => {
                keyboard_competitive::render_competitive_section(self, profile, window, cx)
            }
            SectionId::LightingPower => lighting_power::render(self, profile, window, cx),
            SectionId::GenericCore => generic_fields::render_generic_core(self, profile, window, cx),
            SectionId::MetadataAndExtra => {
                generic_fields::render_metadata_and_extra(self, kind, profile, window, cx)
            }
        }
    }

    fn sync_active_anchor_from_scroll(&mut self, sections: &[DeckSection]) {
        let scrolled = -f32::from(self.scroll.offset().y) + 28.0;
        let mut current = sections.first().map(|s| s.id);
        for (idx, sec) in sections.iter().enumerate() {
            if let Some(bounds) = self.scroll.bounds_for_item(idx)
                && f32::from(bounds.origin.y) <= scrolled
            {
                current = Some(sec.id);
            }
        }
        if let Some(id) = current {
            self.active_section = id;
        }
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let titlebar = chrome::render_titlebar(self, window, cx);
        let status_bar = chrome::render_status_bar(self);

        let workspace: AnyElement = if let Some(profile) = self.profile().cloned() {
            let kind = self.device_kind();
            let sections = self.sections();
            self.sync_active_anchor_from_scroll(&sections);
            let anchor_bar = chrome::render_anchor_bar(self, &sections, cx);

            // 每个区块直接作为 track_scroll 容器的直接子项，保证 bounds_for_item(idx) 1:1 对应锚点索引
            let blocks = sections
                .iter()
                .map(|sec| {
                    let body = self.render_section_body(sec, kind, &profile, window, cx);
                    theme::animate_panel_enter(
                        format!("sec-block-{}", sec.number),
                        div()
                            .flex()
                            .flex_col()
                            .w_full()
                            .max_w(px(1280.))
                            .mx_auto()
                            .mb_6()
                            .child(theme::section_banner(sec.number, sec.title, sec.subtitle))
                            .child(body),
                    )
                })
                .collect::<Vec<_>>();

            let deck = div()
                .id("hardware-deck-scroll")
                .flex_1()
                .min_h_0()
                .w_full()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .bg(rgb(theme::BG_CANVAS))
                .px_6()
                .py_5()
                .children(blocks);

            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(anchor_bar)
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .flex()
                        .child(deck)
                        .vertical_scrollbar(&self.scroll),
                )
                .into_any_element()
        } else {
            empty::render_empty_state(cx)
        };

        div()
            .key_context("Editor")
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(theme::BG_CANVAS))
            .text_color(rgb(theme::TEXT_PRIMARY))
            .on_action(cx.listener(|this, _: &Open, window, cx| this.open_picker(window, cx)))
            .on_action(cx.listener(|this, _: &Save, window, cx| {
                if this.document.is_some() {
                    this.save(false, window, cx);
                } else {
                    this.open_picker(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Export, window, cx| this.save(true, window, cx)))
            .on_action(cx.listener(|this, _: &Undo, window, cx| this.history(false, window, cx)))
            .on_action(cx.listener(|this, _: &Redo, window, cx| this.history(true, window, cx)))
            .on_action(cx.listener(|this, _: &Find, window, cx| {
                if this.profile().is_some() {
                    drawers::open_search_sheet(this, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Cancel, window, cx| {
                this.cancel_inline_edit(window, cx);
            }))
            .on_action(cx.listener(|this, _: &RemovePoint, window, cx| {
                this.remove_point(window, cx);
            }))
            .on_action(cx.listener(|_, _: &NextFocus, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &PreviousFocus, window, cx| window.focus_prev(cx)))
            .on_drop::<ExternalPaths>(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                if let Some(path) = paths.paths().first() {
                    this.request_open(path.clone(), window, cx);
                }
            }))
            .child(titlebar)
            .child(workspace)
            .child(status_bar)
    }
}

impl Focusable for Editor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
```

- [x] **Step 2: 清理旧模块文件 `field.rs`、`input.rs` 并同步更新 `README.md`**

1. 删除已被取代的旧模块文件：`src-gpui/src/field.rs`、`src-gpui/src/input.rs`（注意执行前按危险操作规范确认，或按计划一并确认删除）。
2. 同步更新 `README.md` 中的界面能力描述（去除旧版“较长数组仅显示摘要”过时描述，补充 `gpui-component` 暗黑硬件工作台、多设备自适应与全览锚点导航说明）。

- [ ] **Step 3: 最终验收命令清单（按 `verify-rust.md` 规范：经用户授权后执行，或交由用户运行）**

工作目录：`D:\workspace\code\backend\synapse4-editor`（PowerShell）

1. 格式检查：`cargo fmt --all -- --check`（预期：exit 0，无格式差异）
2. 类型检查：`cargo check --workspace`（预期：零 error；首次拉取/对齐 `gpui-component` 可能触发冷编译，注意保留构建缓存勿中断）
3. Lint 检查：`cargo clippy --workspace`（预期：零 warning / error）
4. 全量测试：`cargo test --workspace`（预期：`synapse4-core` 既有回归测试 + `src-gpui` 新增 `schema::tests`、`device::tests`、`chart::tests` 全部通过）
5. 可视化手测：
   - `cargo run -p synapse4-editor -- "fixtures/synapse4/mouse/v3p_1600×0.175.synapse4"`
     - 核验：无左侧栏、顶部显示 `Razer Viper V3 Pro [MOUSE]`、锚点栏仅显示鼠标非空区块、DPI 5 格矩阵激活切换不改写独立 `/dpi`、曲线画布拖拽实时重算 250 点 LUT、展开精调表内联编辑、右侧滑出 MD5/LUT/搜索抽屉、保存与关闭保护正常。
   - `cargo run -p synapse4-editor -- "fixtures/synapse4/keyboard/Huntsman V3 HE Magnetic 8KHz.synapse4"`
     - 核验：无「动态灵敏度」与鼠标电源、顶部交互 TKL 键位图高亮 `W/A/S/D/SPACE`、`[ 标准 | Hypershift ]` 层切换、触发垂直行程标尺、Rapid Trigger 滑条与 `< 0.4 mm` 提示、`开关的死区`（`响应式 / 中等 / 稳定`）、`游戏模式`（含组合 1~3）、`键盘输入直通 / 游戏手柄覆盖`、`SNAP TAP / SNAP FLEX / 双键敲击优先`、`ColorPicker` 选色。
   - 确认全部通过且用户需要发布二进制时再运行 `cargo build --release -p synapse4-editor`。
#### 本轮自动验收记录（2026-12-05）

- `cargo fmt --all -- --check` 通过。
- `cargo check --workspace --locked` 通过，依赖 `proc-macro-error2 v2.0.1` 有一条 future-incompatibility 提示。
- `cargo test --workspace --locked` 通过，23 项测试全部通过。
- `cargo build --workspace --locked` 通过。
- 接入 Windows 系统动画设置后再次运行上述 fmt / check / test / build，均通过。
- 经批准为 Rust 1.100.0 安装 Clippy 后运行 `cargo clippy --workspace --locked --all-targets`，发现 3 条 `collapsible_if` 警告，均来自计划规定保持零改动的 `src-tauri/src/services/startup.rs`。
- 鼠标与键盘样本均已启动原生窗口并检查页面截图。鼠标首屏从「01 性能与传感」开始，DPI/轮询率卡片正常显示；键盘首屏显示 TKL 键位图与自定义配置区。
- 控件实际操作、键盘页面下方区块、关闭保护和文件写入流程尚未手动验收，最终步骤保持未勾选。
- 固定 GPUI revision 未提供计划所写的 `App::reduce_motion` 接口；已在 GPUI 层通过 Windows `SPI_GETCLIENTAREAANIMATION` 读取系统动画设置，禁用区块淡入和锚点平滑滚动。非 Windows 平台当前使用默认动画行为。
- 当前宿主没有可用的原生桌面输入控制通道。鼠标页面启动及首屏可视布局已核验，控件操作、键盘页面下方区块、关闭保护与文件写入仍待交互验收，最终步骤保持未勾选。
- 本轮对窗口内按钮的自动化输入未能触发 GPUI 控件事件，未将交互检查或真实文件写入记作通过；系统减少动态效果的关闭分支也未通过切换操作系统设置作现场验证。

### 2026-12-05 用户补充范围

**设计依据与决策记录**

- 参考 `fixtures/synapse4/driver_interface/mouse/` 与 `fixtures/synapse4/driver_interface/keyboard/` 中的 10 张 Synapse 4 驱动截图，沿用深色沉降面板、绿色功能标题、紧凑参数行和卡片右上角帮助入口。
- 保留实际配置中的 `false`、`0` 和非空值；`null`、空字符串、空数组以及递归为空的对象不生成参数行或区块。
- 官方截图可确认的术语直接进入词典；产品实现字段补充中文释义时显示“补充释义”标记，并在悬浮和点击时展示原始字段名与 JSON 路径。
- 关闭配置只清空当前文档并返回简洁待机页；窗口关闭仍走原有未保存更改确认。

**增补实现与验收**

- [x] 补全截图对应的路径感知参数释义，加入词典来源标记、原始字段悬浮/点击说明和卡片右上角帮助按钮。
- [x] 按字段实际内容筛选设备区块与子参数，保留 `false` / `0`，隐藏空值和无字段卡片。
- [x] 精简待机页，新增关闭当前配置动作，并让关闭后返回待机页。
- [ ] 核验并修复顶栏操作的真实点击路径与状态反馈。
- [ ] 为词典来源、空值筛选、动态区块构建和文档关闭状态补充回归覆盖。
- [ ] 所有实现完成后执行格式、类型、Lint、全量测试、构建和原生窗口交互验收，记录实际结果。

#### 2026-12-08 续做验证记录

- 词典、来源标记、字段帮助入口、递归空值过滤、动态区块及简洁待机页实现完成；`schema::tests` 和 `device::tests` 覆盖来源分类、空值、`false` / `0` 和样本区块。
- `cargo fmt --all -- --check`、`cargo check --workspace --locked`、`cargo test --workspace --locked`（30 项）、`cargo build --workspace --locked`、`git diff --check` 均通过。
- `cargo clippy --workspace --locked --all-targets` 通过，仍报告共享 `src-tauri/src/services/startup.rs` 的 3 条 `collapsible_if` 告警；该共享服务未改动。Cargo 还报告固定依赖 `proc-macro-error2 v2.0.1` 的未来兼容性提示。
- 鼠标与键盘样本均在 Windows 原生窗口启动成功；物理分辨率截图确认 150% 缩放下窗口居中且顶栏操作可见。点击「关闭配置」后，键盘样本返回待机页且窗口仍保持打开。
- 未保存关闭确认、文件选择/保存/导出、撤销重做及其余顶栏按钮尚未完成真实输入验收，因此整体原生交互验收保持未勾选。初次 DPI 虚拟化截图曾显示窗口被裁切，切换到物理分辨率截图后确认该判断由截图坐标造成，无需调整窗口尺寸。

#### 2026-12-08 驱动界面复刻实现

本节记录前一轮实现与当时的编译结果。键盘菜单、键盘图和行程控件位置以紧随其后的修正记录为准。

- [x] 鼠键菜单按驱动名称与顺序固定展示，产品名居中，当前页为实心绿色胶囊，原始配置入口放在工具栏。
- [x] 主画布采用 #222222，设置卡片采用 #111111，绿色标题常规字重，统一内边距、输入控件宽度与换行策略。
- [x] 键盘图例位于设置区上方，全页统一滚动，设置区在窗口宽度 1000px 以下改为单列，窄窗口键盘可横向滚动。
- [x] 自定义页重排游戏模式、Windows 属性、默认折叠的手柄输入、宏中断、轮询率、死区及手柄设置。
- [x] 触发页按参考排列 SNAP TAP、SNAP FLEX、触发、快速触发、连续快速触发与双键敲击优先。支持键位多选、已有字段批量修改、上下行程竖向滑杆、独立上下灵敏度水平双滑杆和根级全局连续 RT。
- [x] 灯光页拆为亮度、关闭灯光与效果卡片，保留已保存效果预设、颜色控件与高级效果说明。
- [x] 鼠标自定义、性能、电源、校准和高级页分别呈现产品与 LED、X/Y DPI 与轮询率、睡眠与低电量、智能追踪、动态灵敏度与旋转。
- [x] 产品、接收器、轴体与旋转使用用户参考截图中的静态裁图，实际参数由原生控件显示。
- [x] 更新 README、设计规格和本节手动验收清单。
- [x] 本轮运行 cargo fmt --package synapse4-editor，格式化完成。
- [x] 本轮 cargo check --workspace --locked 通过，项目自身零编译告警。
- [x] 本轮 cargo build --workspace --locked 通过，生成 target/debug/synapse4-editor.exe。
- [x] 本轮 git diff --check 通过，核心库与文件服务目录的 Git diff 为空。

编译依赖 proc-macro-error2 v2.0.1 存在 Rust future-incompatibility 提示。本轮验证范围为编译检查和开发版构建，展示、交互、文件流程及驱动生效均待用户手动验收。

#### 2026-12-08 键盘布局、配置切换与滚动修正

- [x] 移除键盘校准菜单与页面，已有 calibratedKeys 数据通过工具栏原始配置访问。
- [x] 键盘图集中到触发页。键帽显示按下触发点，两条水平行程滑杆位于键盘边框内，范围为 0.1–4.0 mm。选键与切层保留页内滚动位置。
- [x] 自定义页通过按键映射 JSON 入口查看与编辑完整 mappings，手柄输入保留默认折叠。
- [x] 顶栏 Profile 与操作按钮组阻断窗口拖动命中。Profile 切换先提交当前内联输入，再更新数据和控件，保留可用的当前分页及键盘层与选键。
- [x] 滚动重绘复用当前 Profile 只读快照，写入和撤销重做清除缓存。未保存状态在数据修改或保存时更新，字段详情和大对象 JSON 在点击时生成，移除整页透明度动画。
- [x] 同步 README、设计规格与本节后附的手动验收清单。
- [x] cargo fmt --package synapse4-editor 完成。
- [x] cargo check --workspace --all-targets --locked 通过，包含现有测试目标的编译，项目自身零编译告警。
- [x] cargo build --workspace --locked 通过，生成 target/debug/synapse4-editor.exe。文件修改时间为 2026-12-08 17:17:33，大小为 58,686,464 字节。
- [x] git diff --check 通过，核心库与文件服务目录的 Git diff 为空。

本轮仅做编译验证，依赖 proc-macro-error2 v2.0.1 仍有 Rust future-incompatibility 提示。配置切换、行程滑杆、文件流程和滚动流畅度由用户按下方清单确认。

当前差异与数据边界

- 鼠标产品标签打开当前层映射列表，具体项通过完整 JSON 编辑，物理按键与导出输入标识的精准对应待样本确认。
- 快速灯效下拉仅使用本文件已保存预设。LED 三种模式现可直接选择，模式编号对应关系见本文件末尾的 2026-12-09 验收记录。
- 较新键盘导出中的 `rapidTrigger` 对象与驱动橙绿色键位对应，逐键开关依据对象存在与否读写，新开启采用 0.4 mm 默认值，驱动导入效果待确认。缺少字段的游戏模式选项禁用并提示原因。
- 实时手柄测试、智能追踪距离、硬件校准和 Chroma Studio 管理由驱动完成。键盘 calibratedKeys 通过工具栏原始配置查看与编辑。
- 动态灵敏度工具布局、DPI 档位行及复杂 JSON 入口仍与驱动有差异，实际一致性待用户查看。
- 搜索可跳转分页并选择键位与层，手柄参数搜索会展开设置。专属设置卡片暂未实现字段滚动定位与高亮。

#### 2026-12-08 驱动界面复刻手动验收

以下条目均待用户操作确认。建议使用同一窗口尺寸对照 fixtures/synapse4/driver_interface/ 中对应截图，逐页记录排版、内容或交互差异。

**通用菜单与输入排版**

- [ ] 打开键盘样本，确认菜单依次为「自定义 / 触发 / 灯光」。打开鼠标样本，确认依次为「自定义 / 性能 / 电源 / 校准 / 高级」。产品名居中位于菜单上方，当前页为实心绿胶囊。
- [ ] 核对画布、黑色卡片、绿色标题、说明文字和控件间距。切页后从页首显示，顶部菜单和文件操作持续可见。
- [ ] 将窗口收窄至 1000px 以下，检查设置变为单列，长文字、数值框、组合键、开关与按钮可以正常显示。进入输入状态后检查有无文字遮挡、溢出或控件重叠。
- [ ] 在触发页、键盘自定义页和鼠标高级页持续使用滚轮及拖动滚动条，检查滚动响应、卡片完整显示与停顿情况。窄窗触发页的键盘可以横向查看。
- [ ] 点击右上角「日常 / 瓦 / cs」来回切换，检查选中高亮、参数内容与 MD5 状态随 Profile 更新，当前分页保留。切换后检查顶栏其他按钮和空白处拖动窗口。

**键盘 · 自定义**

- [ ] 核对顶部紧凑按键映射入口，第一行左侧游戏模式、右侧轮询率与死区，第二行左侧 WINDOWS 属性、右侧宏中断，底部整宽折叠手柄区域。窄窗口按行转为单列。键盘图集中在触发页。
- [ ] 打开「按键映射」的编辑 JSON 入口，核对当前 Profile 的完整 mappings，修改后查看各键位、标准 / Hypershift 层及其他映射子项。
- [ ] 操作已有的 Windows、Alt+Tab、Alt+F4 与组合键设置，检查固定宽度输入、换行和按钮位置。查看缺少导出字段的选项提示。
- [ ] 确认游戏手柄输入默认收起，展开后可查看键盘输入直通与手柄覆盖。查看手柄绑定入口和实时测试说明。
- [ ] 操作轮询率与死区，打开 Windows 键盘属性及游戏控制器设置，核对入口与结果。

**键盘 · 触发**

- [ ] 核对上方键盘及边框内的行程调节区，左列为 SNAP TAP / SNAP FLEX，右列为快速触发 / 连续快速触发 / 双键敲击优先。
- [ ] 清空后单选 W，再多选 A 和 SPACE，检查选中状态、当前显示参考键与混合值提示。取消某键、全选、清空及切换层后检查参数范围。
- [ ] 调整键盘边框内的纵向触发行程滑杆，核对顶部 0.1 mm、底部 4.0 mm、当前读数与所选键。松开滑杆后对应键帽更新。
- [ ] 页面滚动后选键、全选、取消全选和切换标准 / Hypershift，检查页内位置与参数更新。切换右上角 Profile 后，检查当前层、选键与新 Profile 的行程及快速触发读数。
- [ ] 调整快速触发灵敏度，再勾选「独立的上收/下击灵敏度」，确认额外出现同类型的上收滑杆，两条可分别调节。取消勾选后检查单滑杆与保留值。
- [ ] 为默认键位开启和关闭快速触发，多选后统一开启。操作「连续快速触发」后切换所选键，确认它始终显示同一全局状态。
- [ ] 多选已有配置和默认键位，批量修改行程与快速触发开关，检查默认键位生成逐键配置，一条撤销记录可还原本次修改。灵敏度批量调整应用于已开启快速触发的所选键。
- [ ] 查看 SNAP TAP 键对、模式与增删入口，打开 SNAP FLEX 和双键敲击优先的 JSON 数据。

**键盘 · 灯光**

- [ ] 对照「键盘-灯光.png」，核对左侧亮度、关闭灯光和右侧效果。操作亮度、自动熄灯及时间参数。
- [ ] 切换快速与高级效果，查看当前文件已保存的效果编号预设、颜色选择及 Chroma Studio 说明。

**鼠标 · 自定义**

- [ ] 对照「鼠标-自定义.png」，核对产品图、两侧按键标签、标准 / Hypershift 切换、接收器示意和 LED 卡片。
- [ ] 点击产品标签，查看当前层映射列表与具体项 JSON。有映射时检查层筛选，空映射时检查提示。
- [ ] 查看 LED 三种模式说明并切换选项，检查选择状态及保存后的模式编号。

**鼠标 · 性能**

- [ ] 对照「鼠标-性能.png」，核对左列灵敏度 / 鼠标属性和右列轮询率 / 灵敏度匹配。
- [ ] 分别调整当前 X 与 Y DPI，检查读数、输入和滑杆，修改一轴后另一轴控件持续可见。
- [ ] 开启多档位，检查各档 X/Y、当前激活与循环可见状态。当前采用参数行，需对照驱动记录排布差异。
- [ ] 操作有线、无线、游戏内轮询率，查看灵敏度匹配已有值与新校准禁用说明，打开 Windows 鼠标属性。

**鼠标 · 电源、校准与高级**

- [ ] 对照「鼠标-电源.png」，检查左右两卡、闲置睡眠 1–15 分钟、低电量阈值 5–100% 及高轮询率提示。
- [ ] 对照「鼠标-校准.png」，检查居中的智能追踪卡、禁用的非对称中止与距离示意，以及手动重置说明。
- [ ] 对照「鼠标-高级.png」，检查上方全宽动态灵敏度、四项模式、曲线与精调表，以及下方左半列旋转。
- [ ] 切换曲线模式、展开精调、拖动和编辑控制点、添加 / 删除 / 规整，查看 250 点采样表。精调表浮于曲线图右上方，展开、收起和切换控制点时检查图表宽高稳定。收窄窗口后检查浮层位置、坐标输入和内部滚动。
- [ ] 操作旋转开关与角度滑杆，核对读数和跟随旋转的鼠标示意。

**搜索、撤销与文件交接**

- [ ] 使用 Ctrl+K 搜索逐键触发字段，确认进入触发页并选中对应键与层。搜索手柄输入，确认进入自定义页并展开设置。当前页面从页首显示。
- [ ] 从工具栏打开原始配置，查看未知字段、空数组、空对象及 calibratedKeys，编辑后检查其他字段保留。搜索 calibratedKeys 时核对进入原始配置页。
- [ ] 修改一个内联输入后直接点击其他 Profile，核对输入提交到原 Profile。切回后检查该值，在其他 Profile 修改另一值，再来回切换核对数据。
- [ ] 修改行程、快速触发及原始配置后，检查页面及时刷新。撤销 / 重做后再切换 Profile，保存后检查未保存标记消失，导出后检查源文件未保存标记与实际修改状态一致。
- [ ] 修改参数、切换分页和 Profile，操作撤销 / 重做，再保存或导出。重新打开输出文件核对参数、映射其他子项、全局连续 RT 与 MD5。
- [ ] 覆盖保存后检查 .bak，有未保存改动时关闭配置、打开其他文件或退出，核对保存 / 放弃 / 取消。
- [ ] 将导出文件导入驱动，按需检查实际设备生效结果。

编译结果填写于本轮实现记录，以上样式与功能条目均由用户确认。

#### 2026-12-09 性能调整手动验收

本次构建使用 release 优化配置。编辑器视图在未失效时缓存布局和绘制结果，抽屉、对话框和通知作为同级图层渲染。曲线拖动跳过坐标未变化时的刷新，曲线绘制复用主曲线插值对象。滑杆变化仍刷新编辑器，以保持实时读数。实际帧率和体验待用户确认。

- [ ] 使用新构建的 `target/release/synapse4-editor.exe` 分别打开键盘和鼠标样本，观察普通滚轮、拖动滚动条、连续切页和切换 Profile 的流畅度与内容更新。
- [ ] 打开、关闭及快速重开搜索、MD5、原始 JSON、提示与确认对话框，检查动画、遮罩、层级、输入，以及关闭后页面能否继续操作。
- [ ] 拖动键盘行程、快速触发灵敏度和鼠标 DPI、亮度滑杆，检查实时读数、松手写回与撤销。
- [ ] 在鼠标高级页拖动曲线控制点，检查坐标、曲线和拖动响应。
- [ ] 调整窗口尺寸，检查焦点、文件拖放及键盘快捷键。键盘触发页检查单选、多选、切层和切换 Profile 后的参数显示。

本轮仅执行编译检查，以上操作及样式展示由用户确认。

编译记录：`cargo check --workspace --all-targets --locked` 和 `cargo build --release -p synapse4-editor --locked` 通过。release 程序修改时间为 2026-12-09 08:52:46，大小为 27,423,744 字节。`cargo fmt --package synapse4-editor -- --check` 与 `git diff --check` 通过。依赖 `proc-macro-error2 v2.0.1` 有 Rust future-incompatibility 提示。

#### 2026-12-09 触发行程与键位状态手动验收

本轮修正默认键位无法设置、行程轨道方向、扩展键列表与自定义页布局。以下条目均待用户操作确认。

实现与数据解释

- 未保存逐键行程时继承 Profile 的默认行程，字段缺失时回退到 1.2 mm。单纯选键、切层和查看不生成映射，修改行程或开启快速触发时才补全当前层逐键配置。
- 保留已有键位的两个原始行程刻度差值，滑杆联动平移，第二刻度限制在 0–65520。驱动的内部计算规则仍待导入核验。
- 较新桌面导出的「瓦」配置中 W/A/S/D/Q/左 Alt 保存 `rapidTrigger` 对象，与「触发-瓦.png」橙绿色键位对应。因此逐键开关采用对象存在表示开启、移除对象表示关闭。新开启使用 0.4 mm，上下灵敏度相同且独立选项关闭，关闭后再次开启回到此默认值。既有对象保持原值，撤销可恢复关闭前的数据。
- 行程轨道从顶部向下填充。键盘下方扩展键列表已移除，驱动键名与图中修饰键、方向键和功能键对应，图内全选覆盖可配置键。
- 自定义页采用两行双列与底部整宽手柄折叠区。游戏模式保留有明确含义的选项，内部原始字段由原始配置入口访问。

手动清单

- [ ] 使用较新桌面导出，进入「瓦 / 触发」，清空选择后单选未保存参数的 R 或 T，检查键帽与行程控件显示 1.2 mm。只查看后确认文件仍处于原修改状态。
- [ ] 给 R 或 T 修改行程，再开启快速触发，核对键帽颜色与 0.4 mm 默认灵敏度。开启「独立的上收/下击灵敏度」，分别拖动两条滑杆，检查读数。关闭后再次开启，核对恢复默认值，撤销可恢复关闭前的数据。
- [ ] 多选 W 与 R，检查混合值提示、统一行程与快速触发开关。批量操作后检查一条撤销记录还原全部所选键，重做后恢复，未选键保留。
- [ ] 将行程滑杆从上拖至下，检查顶部 0.1 mm、底部 4.0 mm，绿色从顶部填充到滑块，读数随向下拖动增大，松手后键帽更新。检查最小与最大边界。
- [ ] 保留默认键位选择，切换标准 / Hypershift 以及右上角日常 / 瓦 / cs，检查各层、各 Profile 的有效默认值、已有逐键值与快速触发状态。修改后撤销 / 重做，检查滑杆与开关同步。
- [ ] 对照「触发-日常.png」与「触发-瓦.png」，检查已保存行程的绿色、快速触发的橙绿色、选中边框和 SNAP 标记。核对左 Alt、Shift、Ctrl、方向键等与驱动键位对应。
- [ ] 检查键盘下方扩展键列表已消失。全选后核对图内可配置键数量与选择状态，取消全选后再单选。
- [ ] 切换所选键，核对连续快速触发始终使用同一个全局状态。切换全局开关后检查逐键快速触发启用状态。
- [ ] 进入自定义页，检查顶部映射按钮、第一行游戏模式与轮询率 / 死区、第二行 WINDOWS 属性与宏中断、底部默认收起的手柄区域。核对内部 isGameOn、scancode 和重复 combos 原始行已隐藏。
- [ ] 展开手柄区域，检查输入开关、映射入口与测试说明统一显示。将窗口收窄，检查卡片按行转为单列，组合键输入、轮询率按钮与较长文字没有遮挡或重叠。
- [ ] 编辑按键映射 JSON 后切页、切 Profile，检查内容及时更新。修改行程与快速触发，保存并重新打开，检查新生成键位、已有映射其他子项、全局连续 RT 与 MD5。
- [ ] 将导出文件导入驱动，核对新生成键位的行程、快速触发启用与独立灵敏度、连续快速触发，以及最低行程附近的实际行为。

本轮编译记录

- `cargo fmt --package synapse4-editor -- --check` 通过。
- `cargo check --workspace --all-targets --locked` 通过，包含现有测试目标的编译。
- 标准 release 输出路径被正在运行的程序占用，构建更新 exe 时返回拒绝访问。改用独立目录后，`cargo build --release -p synapse4-editor --locked --target-dir target/verify-20261209` 通过。
- 本轮可执行文件为 `target/verify-20261209/release/synapse4-editor.exe`，修改时间为 2026-12-09 09:59:27，大小为 27,432,448 字节。
- `git diff --check` 通过。依赖 `proc-macro-error2 v2.0.1` 有 Rust future-incompatibility 提示。
- 验证范围为格式、编译和差异检查。界面展示、交互、流畅度、保存导出及驱动生效由用户按本节清单确认。

#### 2026-12-09 键位录入与应用名称手动验收

本轮在触发页为 SNAP TAP 和双键敲击优先增加实体按键录入，按键转换为驱动的 `KEY_*` 值。SNAP TAP 可编辑已有键对、按两步新建键对并设置模式，最多四对且会阻止键位重复。双键敲击优先的字符串 `keys` 列表可添加、替换和移除键位。键盘说明文字按语义分行并统一说明行距。应用左上角标题与窗口标题使用 `synapse4-editor`，Windows 可执行文件的 ProductName 和 FileDescription 已使用相同名称。

SNAP FLEX 的现有配置样本中 `singleKeySnapTap.keyList` 均为空，尚无可依据的非空条目来确认实体按键对应的 JSON 字段和值。因此其现有 JSON 编辑入口保持可用，按键录入待取得至少一个已配置 SNAP FLEX 键位的驱动导出后继续实现。

手动清单

- [ ] 打开键盘配置，查看 SNAP TAP、SNAP FLEX 与双键敲击优先说明。在常用窗口和收窄窗口下检查自然断行、句末标点、行距、键帽与按钮是否遮挡或重叠。
- [ ] 点击 SNAP TAP 已有键帽并按另一个键，检查显示名和 JSON 中的 `KEY_*` 值同步变化。尝试录入已被其他键对占用的键，检查提示且配置不变。
- [ ] 分两步新建 SNAP TAP 键对，检查第一键录入后等待第二键的提示、模式默认值、模式选择、删除操作与四对上限。取消录入后确认不会新增半组数据。
- [ ] 在双键敲击优先中添加按键、替换已有按键和删除按键。检查重复键拦截、空列表重新添加、撤销与重做，以及 JSON 中的 `KEY_*` 值。
- [ ] 分别录入字母、数字、空格、标点、方向键、功能键、左右 Shift / Ctrl / Alt 和 Caps Lock，核对每个按键写入的驱动 ID。Esc 用于取消录入。
- [ ] 长按录入键，确认自动重复不会重复写入或触发编辑器快捷键。录入过程中分别使用 Esc、点击其他位置、切页、切换 Profile 和切换到其他应用，检查状态退出。
- [ ] 修改键位后使用撤销 / 重做，再保存、导出并重新打开文件，检查配置值和其他键组字段保持一致。需要时将导出文件导入驱动，确认实际显示与生效。
- [ ] 核对左上角应用名称、窗口标题、任务栏 / Alt+Tab 项及任务管理器中进程名称或描述是否显示为 `synapse4-editor`。
- [ ] 提供一个含非空 `singleKeySnapTap.keyList` 的驱动导出配置后，再验证 SNAP FLEX 键位字段映射、录入、编辑、保存和导入。

本轮自动验证结果

- `cargo fmt --package synapse4-editor -- --check` 通过。
- `cargo check --workspace --all-targets --locked` 通过。该命令只编译检查测试目标，没有运行测试。
- `cargo build --release -p synapse4-editor --locked --target-dir target/verify-20261209` 通过。
- 新构建程序位于 `target/verify-20261209/release/synapse4-editor.exe`，修改时间为 2026-12-09 11:54:01，大小为 27,474,432 字节。PE 版本资源中的 ProductName 与 FileDescription 均为 `synapse4-editor`。
- `git diff --check` 通过。Cargo 对依赖 `proc-macro-error2 v2.0.1` 提示未来 Rust 版本兼容性信息。
- 未启动程序，未运行测试。界面、按键录入、文件操作和驱动生效均由用户按本节清单确认。

#### 2026-12-09 SNAP FLEX 空状态与顶部页签反馈手动验收

SNAP FLEX 键位列表为空时以紧凑的状态文字和同行编辑按钮展示，保留原 JSON 编辑入口。顶部分页页签按下时会短暂改变背景与文字颜色，以便识别点击反馈。

手动清单

- [ ] 打开尚未配置 SNAP FLEX 键位的键盘配置，检查空状态文字与「编辑键位列表」按钮在同一行，卡片没有多余空白；点击按钮确认仍可打开 JSON 编辑器。
- [ ] 在配置过 SNAP FLEX 键位的配置中检查数量仍正确显示，编辑入口仍可用。
- [ ] 点击不同顶部分页页签，检查按下时出现清楚的短暂视觉反馈，并确认页面切换到所选内容。
- [ ] 在较窄窗口中检查空状态文案与编辑按钮不会互相遮挡或溢出。

本轮自动验证结果

- `cargo fmt --package synapse4-editor -- --check` 与 `cargo check --workspace --all-targets --locked` 通过。
- 未启动程序、未运行测试。界面展示与实际操作由用户按本节清单确认。

#### 2026-12-09 键帽渐变、关闭配置与鼠标界面手动验收

快速触发键帽采用绿色至棕色渐变。关闭配置时先提交正在编辑的值，再判断是否需要保存确认，清空文档后刷新窗口。鼠标自定义页的鼠标由矢量轮廓和两侧指示线绘制，鼠标高级页的示意图跟随滑杆角度变化。

LED 模式暂按驱动页面顺序映射为连接状态 `1`、电池状态 `2`、仅电池警告 `3`。现有鼠标导出样本均为 `2`，尚缺另外两种模式的导出样本，需通过驱动逐项切换、导出确认。未知编号不会自动修改，可选择已知选项覆盖。

- [ ] 使用新构建的 `target/release/synapse4-editor.exe` 打开键盘配置，查看启用快速触发的键帽，确认绿色与棕色之间平滑过渡，选中边框、行程数字和 SNAP 标记仍清晰。
- [ ] 打开配置后直接点击顶部「关闭配置」，确认窗口显示「打开一个配置文件」，并能再次打开配置。
- [ ] 修改参数后关闭配置，分别选择「取消」「放弃更改」「保存并继续」，检查取消后仍留在配置页，另外两项返回初始页。保存后重新打开确认值已写入。正在输入的参数未按回车时也重复上述操作，确认修改会参与未保存判断。
- [ ] 对照鼠标自定义页，检查线条鼠标轮廓清晰，两侧八条指示线与标签及鼠标位置连接完整。缩窄窗口检查文字与线条的布局，再点击标签和切换标准 / Hypershift 检查原有入口。
- [ ] 在 LED 指示灯中逐项选择连接状态、电池状态和仅电池警告，检查单选状态、撤销 / 重做、保存并重新打开。分别在驱动中切换并导出三种模式，核对 `indicatorLedStatus` 与页面显示的对应关系，以及导入后驱动显示。
- [ ] 在鼠标高级页拖动旋转角度滑杆至负值、零和正值，检查读数与鼠标轮廓同步旋转，坐标参考线保持固定。松开后切换页面、Profile，执行撤销 / 重做以及保存重开，检查角度和图形同步。

自动验证与交付记录

- `cargo fmt --package synapse4-editor -- --check`、`cargo check --workspace --all-targets --locked` 和 `cargo build --release -p synapse4-editor --locked` 通过。编译包含测试目标，未运行测试。
- `git diff --check` 通过。Cargo 提示依赖 `proc-macro-error2 v2.0.1` 的未来 Rust 版本兼容性。
- 新程序位于 `target/release/synapse4-editor.exe`，修改时间为 2026-12-09 15:16:13，大小为 27,409,408 字节。未启动程序，实际样式、操作、保存导出和驱动对应关系由用户按本节清单确认。

#### 2026-12-09 动态灵敏度精调浮层手动验收

控制点精确数值表改为曲线图右上方的浮层，使用独立边框、阴影和鼠标遮挡。曲线画布固定为 360 逻辑像素高并占满内容区宽度。数值表列表设置高度上限，较多控制点在面板内滚动查看。顶部「展开精调表 / 收起精调表」和浮层内「收起」均可控制显示，收起前提交正在编辑的数值。

- [ ] 打开鼠标配置，进入「高级」，在自定义曲线中点击一个控制点。检查数值表浮于曲线图右上方，图表宽高、坐标轴与控制点屏幕位置稳定。
- [ ] 重复展开、收起精调表，并点击不同控制点。检查选中行与控制点对应，曲线图宽高稳定。
- [ ] 在浮层中修改速度与倍率，按回车或点击其他位置，核对曲线与读数更新。输入过程中点击浮层「收起」或顶部「收起精调表」，再次展开检查数值。
- [ ] 点击浮层空白处、数值输入和操作按钮，检查下方曲线没有误选、拖动或插入控制点。
- [ ] 增加控制点至八个，检查表头及操作按钮可见，面板内部可滚动到最后一行。执行删除、规整、撤销 / 重做，核对表格与曲线同步。
- [ ] 收起浮层后拖动靠近右侧的控制点，再次打开检查坐标。缩窄窗口、调整窗口高度和滚动页面，检查浮层、输入框和滚动条的显示。
- [ ] 切换经典、自然、跳跃与自定义模式，检查预设说明与编辑状态。保存并重新打开文件，核对控制点和 250 点采样表。

本轮验证限于格式、编译和差异检查。界面展示与上述交互待用户操作确认。

- `cargo fmt --package synapse4-editor -- --check`、`cargo check --workspace --all-targets --locked`、`cargo build --release -p synapse4-editor --locked` 与 `git diff --check` 通过。
- 本轮程序位于 `target/release/synapse4-editor.exe`，修改时间为 2026-12-09 15:49:19，大小为 27,415,040 字节。
- Cargo 仍提示 `proc-macro-error2 v2.0.1` 的未来 Rust 版本兼容性。编译包含测试目标，验证范围为编译检查。

#### 2026-12-09 精调浮层关闭与鼠标正视线稿手动验收

精调表在浮层外按下鼠标时提交正在编辑的数值并自动收起。浮层内部点击继续编辑。鼠标图形按 `fixtures/synapse4/mouse/三视图线稿.png` 的左侧正视图重绘，包含倾斜主键前缘、中央桥接结构、滚轮纹理、左右按键分界和左侧两枚侧键。参考图上的 Razer 标志暂未绘制。高级页面的鼠标轮廓继续随旋转角度变化，坐标辅助线保持固定。鼠标自定义页的两侧指示线已调整到对应位置。

- [ ] 展开精调表后点击输入框、表格行、添加 / 删除按钮和浮层收起按钮，检查浮层内部操作不会提前关闭。
- [ ] 在输入框中修改数值后点击曲线图、页面其他区域及「收起精调表」，检查浮层关闭且数值提交，曲线和读数更新。
- [ ] 展开精调表后点击顶部「收起精调表」，检查浮层只收起一次；再次点击「展开精调表」能够正常打开。
- [ ] 打开鼠标自定义页，对照三视图线稿左侧视图，检查页面只显示正视轮廓、按键分界、滚轮纹理及侧键，没有侧视图或底视图内容；核对左右指示线连接到鼠标轮廓。
- [ ] 打开鼠标高级页拖动旋转滑杆，检查正视线稿随角度旋转，坐标辅助线保持水平与垂直；在零角度下检查轮廓对称。
- [ ] 缩窄窗口检查鼠标正视线稿、指示线和两侧标签没有裁切或重叠。

本轮仅执行格式、编译与差异检查。界面样式和上述交互由用户手动确认。

本次构建验证

- `cargo fmt --package synapse4-editor -- --check`、`cargo check --workspace --all-targets --locked`、`cargo build --release -p synapse4-editor --locked --target-dir target/verify-20261209` 和 `git diff --check` 通过。Cargo 提示 `proc-macro-error2 v2.0.1` 的未来 Rust 版本兼容性。
- 可执行文件位于 `target/verify-20261209/release/synapse4-editor.exe`，大小为 27,430,912 字节。实际界面展示与交互由用户按以上清单验证。
