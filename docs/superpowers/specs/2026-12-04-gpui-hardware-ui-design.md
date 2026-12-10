# Synapse 4 原生 GPUI 编辑器前端重塑设计规格

- **日期**：2026-12-04
- **范围**：仅限前端桌面层 `src-gpui/`（以及根 `Cargo.lock` 依赖更新）；已验证的核心逻辑 `crates/synapse4-core` 与文件/日志服务 `src-tauri/src/services/` 保持零改动。
- **已确认设计决策**：
  1. **技术路线**：保持纯 Rust + GPUI 单文件原生 `.exe`（无 WebView2），引入 `gpui-component` + `gpui-component-assets` 组件库并深度覆写暗黑硬件主题。
  2. **视觉风格**：Obsidian Hardware（暗黑硬件工作台），融合 Razer Synapse 4 驱动级视觉语言（绿字模块标题、内联开关、深黑沉降面板、单行轮询率方格、实心绿选中胶囊、示波器曲线画布），彻底消除通用 AI/SaaS 浅灰卡片模板感。
  3. **信息架构**。按 2026-12-08 用户决定采用方案 1「顶部控制台 + 模块分页」，鼠标与键盘沿用参考驱动的固定菜单、顺序与名称，主内容区渲染当前分页。页面内的参数按文件实际字段提供编辑能力。
  4. **多设备与语义**：全面适配鼠标、磁轴/普通键盘及其他雷蛇设备；上下文路径感知中文词典严格对齐官方雷云 4 中文译名与交互语义。

---

## 1. 依赖对齐与运行骨架

### 1.1 `src-gpui/Cargo.toml` 依赖变更

为与本地已验证的 `gpui-component 0.5.2`（`f5d9ab30c31ebbd01dd3787d51499743e0d6043d`）保持单一 `gpui` 版本，将 `gpui` / `gpui_platform` 对齐到同一 Zed 提交：

```toml
[dependencies]
gpui = { git = "https://github.com/zed-industries/zed", rev = "1d217ee39d381ac101b7cf49d3d22451ac1093fe", default-features = false }
gpui_platform = { git = "https://github.com/zed-industries/zed", rev = "1d217ee39d381ac101b7cf49d3d22451ac1093fe", default-features = false }
gpui-component = { git = "https://github.com/longbridge/gpui-component", rev = "f5d9ab30c31ebbd01dd3787d51499743e0d6043d" }
gpui-component-assets = { git = "https://github.com/longbridge/gpui-component", rev = "f5d9ab30c31ebbd01dd3787d51499743e0d6043d" }
serde_json = "1"
tempfile = "3"
synapse4-core = { path = "../crates/synapse4-core" }
```

- 移除原 `unicode-segmentation` 直接依赖与 699 行手写 `src-gpui/src/input.rs`，输入能力全面迁移至 `gpui_component::input::{Input, InputState}`。
- `crates/synapse4-core`、`src-tauri/src/services/backup.rs`、`src-tauri/src/services/startup.rs`、`src-tauri/icons/icon.ico` 不做修改。

### 1.2 应用入口与资产组合（`src-gpui/src/main.rs`）

1. `AppAssets` 组合实现 `gpui::AssetSource`：
   - `"app-icon.ico"` 返回嵌入式 `../../src-tauri/icons/icon.ico`。
   - 应用内置自定义 SVG（如极简设备徽标/标尺图标）按前缀匹配返回静态字节。
   - 其余路径（包括 `icons/...` Lucide SVG 图标）全部委托给 `gpui_component_assets::Assets`。
2. `gpui_platform::application().with_assets(AppAssets).run(...)` 内初始化顺序：
   - `gpui_component::init(cx);`
   - `theme::apply_obsidian_hardware_theme(cx);`
   - `editor::bind_keys(cx);`
   - `cx.set_quit_mode(QuitMode::LastWindowClosed);`
3. 窗口选项使用 `TitleBar::title_bar_options()`（透明标题栏由自定义 `TitleBar` 接管），窗口根视图创建为 `cx.new(|cx| Root::new(editor_view, window, cx))`，以启用 `WindowExt` 的 `open_sheet`、`open_alert_dialog`、`push_notification` 能力。
4. 保留 `window.on_window_should_close` 回调并委托给 `Editor::should_close`（有未保存修改时打开 `AlertDialog` 拦截退出）。

---

## 2. 模块拆分与职责边界

将现有 2,278 行单体 `editor.rs` 拆分为职责单一、接口清晰的模块：

| 模块文件 | 职责 | 对外边界 / 依赖 |
|---|---|---|
| `src-gpui/src/main.rs` | 启动日志、资产组合、`gpui-component` 初始化、窗口与 `Root` 装配 | 仅调用 `theme`、`editor`、`startup` |
| `src-gpui/src/theme.rs` | Obsidian Hardware 暗黑主题覆写（Token、圆角、阴影、字体）+ 驱动级基础组合件 | 依赖 `gpui`、`gpui_component` |
| `src-gpui/src/device.rs` | 设备类别识别、USB PID 型号兜底表、按设备生成驱动分页、按路径分配搜索目标 | 依赖 `serde_json`、`synapse4_core` |
| `src-gpui/src/schema.rs` | 路径感知中文语义词典、官方枚举双向映射、键名清洗、磁轴原始刻度参考换算 | 仅依赖 `serde_json`（纯函数，易单测） |
| `src-gpui/src/document.rs` | `.synapse4`/`.json` 读取、写入（含 `.bak` 备份）、Profile 切换、撤销/重做与实时 MD5 | 保持现有契约不变 |
| `src-gpui/src/chart.rs` | 动态灵敏度坐标系、命中检测、拖拽边界约束、250 点 LUT 重算、`0.01` 规整与示波器绘制 | 依赖 `synapse4_core::spline`、`theme` |
| `src-gpui/src/panels/mod.rs` | 面板模块导出与共享辅助结构 | 供 `editor.rs` 调用 |
| `src-gpui/src/panels/chrome.rs` | 集成 `TitleBar`（应用名/Profile/动作组）、92px 产品名与胶囊菜单区、28px 底部状态栏 | 读取 `Editor` 状态并派发事件 |
| `src-gpui/src/panels/empty.rs` | 未打开文件时的暗黑硬件待机拖放台 | 触发打开文件/拖放 |
| `src-gpui/src/panels/mouse_sensor.rs` | 性能页独立 X/Y DPI、档位参数行、有线/无线/游戏内轮询率与灵敏度匹配，高级页旋转卡片 | 通过 `Editor::apply` 写回 |
| `src-gpui/src/panels/mouse_curve.rs` | 动态灵敏度绿字标题与开关、模式切换、示波器画布、可展开右侧控制点精确数值表 | 通过 `Editor::apply_curve` 写回 |
| `src-gpui/src/panels/keyboard_visual.rs` | 触发页交互式 TKL 键盘、键帽触发点读数、边框内行程滑杆与标准 / Hypershift 切换 | 按当前层关联文件中已有映射，选键与切层保留页内滚动位置 |
| `src-gpui/src/panels/keyboard_magnetic.rs` | 触发页键盘与双列设置、逐键 RT 灵敏度、全局连续 RT，自定义页死区与轮询率 | 按字段存在性选择性渲染 |
| `src-gpui/src/panels/keyboard_competitive.rs` | Snap Tap、Snap Flex、双键敲击优先、中断键配置、游戏模式（含组合 1~3）、游戏手柄输入自定义 | 按字段存在性选择性渲染 |
| `src-gpui/src/panels/lighting_power.rs` | 背光亮度、快速灯效与 `ColorPicker`、自动熄灯、无线低电量阈值、无线休眠、指示灯 | 跨设备按字段存在性渲染 |
| `src-gpui/src/panels/generic_fields.rs` | 配置元数据（`name` / `guid`）及任意扩展/未知字段检查器 | 保证 100% 未知字段可见可改无损保留 |
| `src-gpui/src/panels/drawers.rs` | 右侧 `Sheet`（MD5 校验、250 点采样表、全局搜索 `Ctrl+K`、复杂 JSON 编辑）、`AlertDialog`、`Notification` | 使用 `gpui_component::WindowExt` |
| `src-gpui/src/editor.rs` | 顶层 `Editor` 视图状态、文件操作、快捷键绑定、内联 `InputState` 管理、顶部菜单、页内滚动与搜索跳页协调 | 编排全部 `panels/*` |

---

## 3. Obsidian Hardware 暗黑硬件视觉系统（`theme.rs`）

通过 `Theme::change(ThemeMode::Dark, None, cx)` 后显式覆写 `Theme::global_mut(cx)`，消除 `gpui-component` 默认 shadcn 观感，统一贴近 Razer Synapse 4 驱动质感：

### 3.1 色彩与层级 Token

| 角色 | Hex | 用途 |
|---|---|---|
| `BG_CHROME` | `#161616` | 顶栏 `TitleBar`、底部状态栏、极深画布槽 |
| `BG_CANVAS` | `#222222` | 主工作区与设备菜单背景 |
| `BG_PANEL` | `#111111` | 硬件模块沉降面板底色 |
| `BG_PANEL_HEADER` | `#111111` | 与正文同底色的面板标题、表头底色 |
| `BG_CONTROL` | `#202020` | 数值槽、轮询率未选中格、胶囊轨道、键帽槽 |
| `BG_HOVER` | `#303030` | 控件悬停态、列表行悬停态 |
| `BORDER_SUBTLE` | `#303030` | 面板 1px 结构边、细线检查器分隔线 |
| `BORDER_STRONG` | `#555555` | 交互控件描边、键帽边框、输入框默认描边 |
| `RAZER_GREEN` | `#44D62C` | 绿字模块标题、启用态开关、实心绿激活胶囊、激活轮询率/档位边框、主保存按钮 |
| `RAZER_GREEN_SOFT` | `#44D62C` @ 14% | 选中档位/选中键位/选中控制点行柔和底 tint |
| `CURVE_AMBER` | `#F59E0B` | 动态灵敏度响应曲线主线、Rapid Trigger 滑标、未保存徽标与警告 |
| `TEXT_PRIMARY` | `#DDDDDD` | 主文案、数值读数、键帽字样 |
| `TEXT_SECONDARY` | `#AAAAAA` | 项说明、次级标签、轴标签 |
| `TEXT_MUTED` | `#808080` | 原始 JSON 键提示、网格刻度、快捷键徽标 |
| `ERROR_RED` | `#EF4444` | 校验失败、破坏性删除动作提示 |

### 3.2 几何、字体与驱动级基础构件

- **收紧圆角与零杂乱投影**：`theme.radius = px(5.)`、`theme.radius_lg = px(7.)`、`theme.shadow = false`，完全依靠明度分层与 `1px` 结构边建立层次。
- **字体规范**：UI 文本采用系统字体（Windows Segoe UI），所有数值（DPI、Hz、mm、%、分钟、坐标、MD5、PID、原始刻度）统一使用等宽字体（`Cascadia Mono` / `Consolas`）。
- **驱动级复用构件**：
  - `driver_panel(title, inline_control, right_slot, description, body)` 使用 `16px` 常规字重绿色标题、同行开关和帮助入口。标题与正文同底色，内容左右各 `24px` 内边距。
  - `polling_rate_strip(id, options, selected, on_select)`：单行等宽方框格（如 `125 / 250 / 500 / 1000 / 2000 / 4000 / 8000`），选中项为 `1px #44D62C` 边框 + 暗绿底色。
  - `pill_switch(id, options, selected, on_select)`：黑底圆角槽 + 实心 `#44D62C` 黑字选中胶囊（用于 `[ 标准 | Hypershift ]`、`[ 响应式 | 中等 | 稳定 ]`、曲线模式切换）。
  - `inspector_row(label, description, raw_key, control)` 使用可换行布局，左侧中文名与说明可收缩，右侧控件固定自身宽度。窄窗口中换行，长值裁切显示。

---

## 4. 多设备自适应模型与中文语义词典

### 4.1 设备识别与 PID 型号兜底（`device.rs`）

1. **设备类别推断**：优先读取 `document.category`（大小写不敏感匹配 `MOUSE`、`KEYBOARD`、`HEADSET`/`AUDIO`、`CONTROLLER`/`KEYPAD`），缺失时根据 Profile 顶层键辅助判定（含 `dpi` / `dpiStages` / `dynamicSensitivity` 判为 `Mouse`；含 `actuationPoint` / `snapTap` / `gamingMode` / `bottomDeadzone` 判为 `Keyboard`；其余判为 `Generic`）。
2. **设备名称解析**：
   - 若 `document.device_name` 非空，直接展示。
   - 若为空（如官方导出的鼠标配置 `v3p_1600×0.175.synapse4` 仅有 `productId: 192`），查内置雷蛇 USB PID 映射表（参考 OpenRazer 公开 USB PID 表并收录常见 Synapse 4 型号，至少包含 `0x00C0 (192) → Razer Viper V3 Pro`、`0x02EA (746) → Razer Huntsman V3 HE Magnetic Tenkeyless 8KHz`、`0x00B6 → Razer DeathAdder V3 Pro`、`0x00AA → Razer Basilisk V3 Pro`、`0x02A6 → Razer Huntsman V3 Pro`、`0x02A7 → Razer Huntsman V3 Pro Tenkeyless` 等）；未命中时展示 `Razer <类别中文名> (PID 0xXXXX)`。

### 4.2 驱动菜单与参数可用性

`device::build_sections(kind, profile)` 为有内容的鼠键配置提供固定顺序的分页。

| 设备 | 顶部菜单顺序 |
|---|---|
| 鼠标 | 自定义 / 性能 / 电源 / 校准 / 高级 |
| 键盘 | 自定义 / 触发 / 灯光 |

「原始配置」通过工具栏进入，提供包括空数组、空对象和未知字段在内的完整参数检查器。音频、手柄及未知设备继续按文件内容生成通用参数与灯光电源页面。

参数控件依据实际 JSON 类型与字段显示。普通键盘保留驱动菜单，对缺少磁轴参数的键位显示说明。当前样本缺少独立快速触发启用字段、部分游戏模式选项和硬件校准协议，这些位置使用禁用控件或驱动操作说明。LED 与灯效编号保留原始值，中文枚举对应关系需要进一步导出样本。

### 4.3 路径感知中文语义词典（`schema.rs`）

词典查询签名采用 `describe(pointer_path: &str, key: &str, value: &Value) -> FieldMeta`（含 `title`、`description`、`unit`、`enum_display`），避免 `"0"`、`"1"`、`"value"`、`"state"` 在不同模块下歧义。核心官方校准确认词条如下：

| 路径 / 键 | 官方中文标题 | 说明与值格式化规则 |
|---|---|---|
| `/dpi/x`, `/dpi/y` | `X 轴 DPI` / `Y 轴 DPI` | 单位 `DPI` |
| `/dpiStages/enable` | `启用多档位切换` | 布尔开关 |
| `/dpiStages/active` | `当前激活档位` | 1 基档位序号（与档位参数行联动） |
| `/dpiStages/count` | `启用档位数量` | 整数 |
| `/dpiStages/stages/*/visible` | `循环切换显示` | 是否参与鼠标 DPI 键循环 |
| `/dpiStages/stages/*/independent` | `X/Y 轴独立设定` | 布尔 |
| `/pollingRate` | `有线轮询率` | 单位 `Hz`，说明「数据在一秒内的更新频率 (Hz)」 |
| `/pollingRateWireless` | `无线轮询率` | 单位 `Hz` |
| `/inGamePollingRate/state` | `游戏内智能轮询率` | `0` 关闭 / `1` 开启 |
| `/rotation/isEnabled`, `/rotation/value` | `传感器旋转角度校正` | 单位 `°`，补偿鼠标握姿偏角 |
| `/dynamicSensitivity/state` | `动态灵敏度` | `0` 关闭 / `1` 开启 |
| `/dynamicSensitivity/mode` | `曲线模式` | `0 经典` / `1 自然` / `2 跳跃` / `3 自定义` |
| `/lowPowerMode` | `低电量省电阈值` | 单位 `%`，电量低于该比例进入低功耗 |
| `/powerSavingValue` | `无线闲置休眠` | 单位 `分钟` |
| `/indicatorLedStatus` | `状态指示灯模式` | 保留原始整数透明可改（不臆测未核实枚举名） |
| `/actuationPoint/0`, `/actuationPoint/1` | `按下触发点` / `抬起重置点` | 单位 `mm`（全局 `0.1–4.0 mm`） |
| `/bottomDeadzone/value` | `开关的死区` | `low → 响应式`、`medium → 中等`、`high → 稳定`（底层原样回写英文枚举；未知字符串原样展示） |
| `/continuousRapidTrigger` | `CONTINUOUS RAPID TRIGGER` | 根级全局开关，统一控制所有已开启快速触发的键位 |
| `/snapTap` | `SNAP TAP` | `LAST_INPUT → 最后的输入`，键名清洗 `KEY_` 前缀（如 `KEY_A → A`） |
| `/singleKeySnapTap` | `SNAP FLEX` | 说明「按键在松开断点时激活指定输出」 |
| `/dualKeypressPriority` | `双键敲击优先` | 展示并编辑键组 |
| `/interruptKey` | `中断键配置` | `interruptionKey`（`any → 任意键`）与 `interrupts` |
| `/gamingMode` | `游戏模式` | `state` 开关；`isWindowsKeyDisabled` 禁用 Windows 键；`isAltTabDisabled` 禁用 Alt + Tab；`isAltF4Disabled` 禁用 Alt + F4；`customGameMode.combos` 自定义禁用组合 `1~3` |
| `/isEnableKeyboardKeys` | `键盘输入直通` | 说明「即使按键已映射到摇杆控制操作，也允许键盘输入」 |
| `/isGamepadOverride` | `游戏手柄覆盖` | 说明「禁用已分配给游戏手柄功能的按键录入键盘输入」 |
| `/mappings/*/mapping/*/actuationPoint/*` | `单键按下触发 / 抬起重置` | 显示换算毫米参考（`raw / 16380.0`，如 `4914 ≈ 0.30 mm`、`13104 ≈ 0.80 mm`）并同步展示/安全编辑原始硬件整数刻度 |
| `/mappings/*/mapping/*/rapidTrigger` | `RAPID TRIGGER` | `makeSensitivity` 下击灵敏度 / `breakSensitivity` 上收灵敏度（`10 → 1.0 mm`、`8 → 0.8 mm`，保留 `0.1 mm` 整数写回）；`isEnableUpStroke` 独立的上收/下击灵敏度 |
| `/brightness/isEnabled`, `/brightness/value` | `背光灯效` / `背光亮度` | 单位 `%`（`0–100%`） |
| `/quickEffects/selectedEffectId` | `快速灯效模式` | 保留整数透明可改 |
| `/quickEffects/selectedEffectSetting/color1` | `主灯光颜色` | HEX 颜色预览 + `ColorPicker` |
| `/switchOffLighting` | `自动熄灯` | `isDisplayOn` 显示器息屏时关灯；`isIdleEnabled` 闲置自动关灯；`idleMinutes` 闲置时长（分钟） |

---

## 5. 方案 1 顶部控制台与模块分页

### 5.1 顶部控制台与模块菜单（`panels/chrome.rs`）

- 标题栏显示应用名称、设备类别、未保存状态、Profile 切换与文件工具。设备产品名在下方菜单区居中。
- 菜单区高 `92px`，下方使用 `28px` 高胶囊，当前页为实心绿底黑字。菜单名称与顺序采用 4.2 节中的驱动菜单，窄窗口可横向滚动。
- 工具栏提供打开、关闭配置、撤销、重做、搜索、原始配置、MD5、导出和保存。关闭配置返回待机页。
- 各页使用一个纵向滚动区，产品图与设置内容一起滚动。切页后从页首显示，顶部控制台与菜单持续可见。页间切换保留键盘层与选键，切换 Profile 时保留当前分页、层与选键并重建控件状态，打开文件时重置。
- 底部状态栏显示文件名、PID、Profile 数量和状态。

### 5.2 鼠标五个分页

1. **自定义**采用产品图居中、两侧按键标签、下方层切换及 LED 卡片的结构。产品标签打开当前层映射列表，选择列表项后编辑对应完整 JSON。当前尚缺物理标签与导出输入标识的对应关系，LED 三种名称与编号也需要样本确认，模式编号可单独编辑。
2. **性能**左列为灵敏度与 Windows 鼠标属性入口，右列为轮询率与灵敏度匹配。当前 X/Y DPI 始终分别显示数值输入和滑杆，开启多档位后展示各档 X/Y、激活与可见参数行。有线、无线及游戏内轮询率按文件字段分组。匹配值可编辑，实时新校准入口禁用。
3. **电源**左列无线闲置休眠，右列低电量阈值，分别采用 `1–15` 分钟与 `5–100%` 滑杆。显示驱动中高轮询率对低能耗模式的提示。
4. **校准**以居中的 `750px` 智能追踪卡片展示非对称中止、追踪距离与手动重置说明。样本缺少相关参数，控件禁用，实际校准需在驱动完成。
5. **高级**上方为全宽动态灵敏度，四项模式横排，默认画布高 `320px`。精调时画布高 `360px`，宽窗口右侧为 `330px` 数值表，`1100px` 以下上下排列。下方左半列为旋转卡片与角度滑杆。画布保留控制点拖动、插入、删除、规整和 250 点 LUT 工具，当前工具排布与参考驱动仍有差异。

### 5.3 键盘三个分页

**触发页键盘图例**采用精简 TKL 键帽轮廓与标准 / Hypershift 切换。图例位于设置上方，窄窗口横向滚动。点击键帽切换选中状态，支持多选、全选和清空。键帽显示按下触发点（mm），键盘边框内嵌入按下触发点与抬起重置点两条水平滑杆，方向为左 `0.1 mm`、右 `4.0 mm`。
1. **自定义**左列依次为按键映射 JSON 入口、游戏模式、WINDOWS 属性、默认折叠的游戏手柄输入自定义及宏中断，右列为轮询率、开关死区与手柄设置。游戏模式支持文件已有的 Windows、Alt+Tab、Alt+F4 与自定义组合项。缺少导出字段的菜单键、Alt+Space 和仅游戏时应用显示禁用说明。组合键输入固定宽度并可换行。Windows 属性入口打开系统键盘与游戏控制器设置。
2. **触发**左列为 SNAP TAP、SNAP FLEX，右列为快速触发、连续快速触发、双键敲击优先。两列在窗口宽度小于 `1000px` 时改为单列，全页统一纵向滚动。
   - 多选键参数不同时，提示当前作为显示参考的键。修改应用到所选键中已存在该参数的映射，每次操作合并为一次写回。
   - 行程控件与键帽位于同一键盘边框内，两个 `0.1–4.0 mm` 滑杆通过当前层选键确定写回位置。
   - 快速触发使用水平灵敏度滑杆，方向为左 `1.0 mm`、右 `0.1 mm`。勾选独立上收 / 下击后显示第二条同类型滑杆。样本无独立启用字段，启用控件禁用并说明原因。
   - 连续快速触发使用根级 `/continuousRapidTrigger` 一个全局开关，作用于所有已启用快速触发的键位。
   - SNAP TAP 提供按键录入、最多四组键对与模式编辑；双键敲击优先的字符串键组支持按键录入、替换和移除。两者将实体按键转换为驱动使用的 `KEY_*` 值。SNAP FLEX 当前样本的 `keyList` 均为空，非空项目结构未确认前继续通过 JSON 编辑。
3. **灯光**左列亮度与关闭灯光，右列效果。快速 / 高级效果使用胶囊切换，快速列表仅使用本文件已保存的预设编号与参数。高级效果提示在 Chroma Studio 管理。已校准键位数据通过原始配置访问。

### 5.4 参考插图与实现差异

产品、接收器与鼠标旋转插图均从 `fixtures/synapse4/driver_interface/` 截图中裁取，嵌入程序并缓存解码源。插图为静态示意，参数变化由原生滑杆和读数显示。

当前实现保留完整 JSON 编辑入口，以支持已有文件结构。鼠标物理按键精准绑定、LED 与灯效中文枚举、动态灵敏度工具排布和硬件专用能力仍与驱动有差异。逐页手动清单以本轮实现能力为准，视觉一致性由用户实际查看确认。

### 5.5 右侧抽屉、确认对话框与轻提示（`panels/drawers.rs`）

- **MD5 签名校验 `Sheet`**：展示原始 Hash、当前实时计算 Hash、一致性状态标签与一键复制按钮。
- **250 点硬件采样表 `Sheet`**：展示序号 `#001..#250` 与 10 位小数采样值，支持自定义暗黑滚动条流畅浏览。
- 配置项全局查找 `Sheet`（`Ctrl+K`）按中文释义、说明与 JSON 路径检索当前 Profile。点击结果后关闭抽屉、切换对应分页并从页首显示。逐键触发结果自动选中对应键位与层，手柄输入结果展开对应设置。字段检查器可显示临时高亮，驱动专属卡片当前仅提供跳页与选键。
- **复杂字段 JSON 抽屉**：对于非标数组/深层嵌套对象，支持在右侧 `Sheet` 内以等宽输入编辑原始 JSON 并带即时语法错误提示。
- **未保存修改拦截**：打开新文件或关闭窗口且 `dirty() == true` 时弹出 `gpui-component` `AlertDialog`（取消 / 放弃更改 / 保存并继续）。
- **操作反馈**：保存成功、导出成功、文件格式不支持、保存失败等反馈统一通过 `window.push_notification(...)` 以右上/右下轻提示 Toast 展示并自动淡出。

---

## 6. 动效规范

全部动效基于 `gpui` 原生 `Animation` / `SpringAnimation` 与 `gpui-component` 内置过渡实现，并自动遵守系统 `App::reduce_motion` 设置（开启减少动态效果时直接渲染终态）：

| 交互场景 | 时长 / 曲线 | 行为 |
|---|---|---|
| 按钮 / 键帽 / 档位格悬停与按压 | `100–140ms` 线性/缓出 | 仅做边框提亮与背景微调，按压轻微反馈 |
| `Switch` 开关与实心绿胶囊切换 | `160–180ms` `ease_out_quint` / 轻弹簧 | 滑块顺滑位移，状态切换干脆不拖沓 |
| 右侧 `Sheet` 抽屉与 `AlertDialog` 进出 | `180–200ms` `ease_out_quint` | 侧向滑入 + 淡入，关闭反向略快（`140ms`） |
| 顶部模块菜单切换 | 即时切换 | 页面内容直接显示，滚动重绘复用配置快照 |
| 查找定位 / 参数保存高亮脉冲 | `380ms` 单次缓出 | 支持高亮的检查器行短暂呈现雷蛇绿描边后淡回默认态 |
| 动态曲线模式切换与控制点精调展开 | `160ms` 淡入微位移 | 面板显隐柔和，拖拽控制点本身保持 0 延迟跟手 |

禁止使用持续呼吸灯、无意义背景流光、大位移弹跳等分散注意力的“AI 展示型动效”。

---

## 7. 数据流不变式、错误处理与验证计划

### 7.1 数据流与无损写回不变式

1. **单向修改入口**：所有 UI 控件修改最终汇入 `Editor::apply(pointer, value)` 或 `Editor::apply_curve(result)`，经 `Document::replace_profile` 推入撤销栈（上限 100 步）并重算 `computed_hash` 与 `hash_valid`。
2. **未知结构保真**：`schema.rs` 仅改变展示文案与语义控件，绝不丢弃、重排或改写未触碰的 JSON 字段；数字整数与浮点规范继续由 `synapse4-core` 保证。
3. **错误与并发保护**：沿用 `busy` 标志防止系统文件选择器重入；非法文件扩展名、读取失败、JSON 语法错误、保存失败均不破坏内存文档状态，以明确中文提示反馈用户；覆盖保存始终经 `backup::write_document` 创建 `.bak` 备份。

### 7.2 本轮验证范围与手动交接

本轮按用户要求仅进行编译验证，完成全部修改后运行 `cargo check --workspace --locked` 与 `cargo build --workspace --locked`。格式化与 `git diff --check` 用于检查源码和补丁。实际展示、交互、文件保存、驱动导入与硬件生效由用户操作确认，逐页清单位于实现计划末尾的「2026-12-08 驱动界面复刻手动验收」。

此前设计阶段的测试命令与记录保留在实现计划历史 Task 中。本轮编译结果在该计划最新实施记录中填写。
