# synapse4-editor 项目开发计划（Tauri v2 + Rust）

> **文档状态**：编辑器开发与 Windows 打包已完成。按用户决定跳过 Razer Synapse 4 官方客户端导入验收，由用户自行验证。
> **适用执行流**：开工后可按任务顺序逐项 TDD 实施（每项任务独立可测试、独立可提交）。

## 执行状态

| 任务 | 状态 | MCP Task ID |
| --- | --- | --- |
| Task 1：Workspace 与核心模型 | 已完成 | `43c11177-146e-41fe-b910-a9ebe7aed821` |
| Task 2：规范化 JSON 与 MD5 | 已完成 | `01941ee7-b23e-4642-8f67-9c7200b4adf2` |
| Task 3：编解码与无损回写 | 已完成 | `ed14f7d2-e38b-424a-a173-3e43096a734c` |
| Task 4：样条、LUT 与精度规整 | 已完成 | `ee50c0d7-ec0e-4aa8-bb15-1e7a277db5de` |
| Task 5：前端工程与 Tauri 壳 | 已完成 | `ea1c01d9-b370-466f-ab6d-1243f454e5b2` |
| Task 6：IPC 与自动备份 | 已完成 | `9fa16c47-1702-409a-b9f8-a6c9a92ec10a` |
| Task 7：taxonomy 与通用兜底 | 已完成 | `cfc590d4-ff42-438b-94f2-297336aef600` |
| Task 8：正交树布局 | 已完成 | `2e3cd2a2-02f1-4458-8a10-dc682946c384` |
| Task 9：编辑器状态与撤销栈 | 已完成 | `f11a0c84-829d-494c-ad18-8770111474df` |
| Task 10：画布与树视图组件 | 已完成 | `77a167d4-027a-4671-a5f6-fde5138a8661` |
| Task 11：动态曲线编辑器 | 已完成 | `6321e4ca-e8b2-4bed-9528-239875ef9378` |
| Task 12：DPI 与通用编辑抽屉 | 已完成 | `b4dfcd2e-7adf-4435-aa7e-ede144f566bf` |
| Task 13：顶栏与悬浮弹层 | 已完成 | `e18e7771-45a1-463b-b576-d39e7e130712` |
| Task 14：折页原始 JSON 编辑器 | 已完成 | `c855091e-54ab-4350-9606-0a6c3ad9ce2e` |
| Task 15：桌面交互与打包验收 | 已完成（官方客户端导入由用户自行验证） | `ae156c32-5fcd-4ed0-b4d2-b5ca8aa9246b` |

## 执行记录

| 时间（UTC） | 操作 | 验证与结果 |
| --- | --- | --- |
| 2026-12-01 09:31 | 初始化本地与 MCP 任务跟踪，开始 Task 1 | MCP 已建立 15 项任务；Rust 1.98.0、Node.js v24.22.1、pnpm 12.14.0 可用 |
| 2026-12-02 00:39 | 完成 Task 1 | cargo check 通过。使用命令级 crates.io sparse 源解决 Git 镜像等待。已重新建立 MCP 任务并同步 Task 1 完成。 |
| 2026-12-02 00:41 | 完成 Task 2 | canonical 3 项测试通过，涵盖递归排序、UTF-8、精确 MD5 与 ECMAScript 浮点格式。MCP 已同步。 |
| 2026-12-02 00:43 | 完成 Task 3 | 3 个文件 7/7 Profile MD5 匹配，往返结构一致，补充验证未知键与编辑后重签名。 MCP 已同步。 |
| 2026-12-02 00:45 | 完成 Task 4 | 核心库 7 项测试通过，7/7 Profile MD5、1000/1000 LUT 位级匹配，规整后相邻 X 保持 0.01 间隔。 MCP 已同步。 |
| 2026-12-02 00:51 | 完成 Task 5 | pnpm install、pnpm build、cargo check --workspace 通过。pnpm tauri dev 启动 Windows 主窗口，窗口句柄有效并创建 WebView2 进程。 MCP 已同步。 |
| 2026-12-02 00:56 | 完成 Task 6 | cargo test --workspace 11 项通过，覆盖真实文件读写、原子替换与备份。浏览器回退 2 项行为测试和 pnpm build 通过。原生界面调用在集成阶段验证。 MCP 已同步。 |
| 2026-12-02 00:58 | 完成 Task 7 | 真实设备字段分组、已知 PID 及未知设备扩展分类已实现，taxonomy 两项测试和 TypeScript 检查通过。 MCP 已同步。 |
| 2026-12-02 00:59 | 完成 Task 8 | 树布局 2 项测试通过，验证无重叠、折叠裁剪、深度与数组上限和折线锚点。 MCP 已同步。 |
| 2026-12-02 01:02 | 完成 Task 9 | Zustand 编辑、跨 Profile 撤销重做、还原、50 步上限与签名同步已通过测试。 MCP 已同步。 |
| 2026-12-02 01:05 | 完成 Task 10 | 真实鼠标和键盘样本组件测试覆盖树折叠、专用曲线入口、缩放与缩略图，生产前端构建通过。浏览器手势与视觉留待集成验证。 MCP 已同步。 |
| 2026-12-02 01:13 | 完成 Task 11 | Edge 实测 P1 手输 1.23，P2 拖拽 1.30→1.40，曲线与引用系列正确显示。前端构建通过，LUT/MD5 综合联动在弹层完成后复核。 MCP 已同步。 |
| 2026-12-02 01:16 | 完成 Task 12 | Edge 已验证 DPI X/Y 联动、可见性和激活档位，以及通用枚举编辑。类型检查通过。 MCP 已同步。 |
| 2026-12-02 01:19 | 完成 Task 13 | Edge 验证中文和字段名搜索、展开定位、250 行 LUT 与编辑后差值及 MD5 联动。前端构建通过。 MCP 已同步。 |
| 2026-12-02 01:23 | 完成 Task 14 | Edge 验证折页显隐、无效 JSON 拦截、含中文扩展字段的 Base64 预览与重签名。生产前端构建通过。 MCP 已同步。 |
| 2026-12-02 02:13 | 完成 Task 15 自动化验证与 Windows 打包 | 快捷键、文件拖放、窗口标题及脏状态关闭保护已实现并通过定向测试。`cargo test --workspace` 11 项、前端 20 项、TypeScript 检查、生产构建及 `pnpm tauri build` 均通过，生成免安装 EXE、NSIS 与 MSI。按用户决定跳过 Razer Synapse 4 官方客户端导入验收，由用户自行验证。 |
| 2026-12-02 02:33 | 准备键盘真机验收文件 | 使用 Windows 构建程序将键盘样本的“日常”Profile 有线轮询率由 8000 Hz 改为 4000 Hz，保存为 `target/release/acceptance/keyboard-edited.synapse4`。程序显示签名匹配，备份 SHA-256 与原样本一致。官方客户端导入及设备生效仍待验证。 |
| 2026-12-02 02:47 | 修复干净窗口关闭权限 | 复现 `window|destroy not allowed by ACL`，为主窗口增加 `core:window:allow-destroy`。重新打包 EXE、NSIS 和 MSI，前端 20 项测试通过；未连接调试器时，空窗口与已加载键盘文件的干净窗口均在关闭请求后正常退出。官方客户端真机导入仍待验证。 |
| 2026-12-02 02:49 | 实测脏窗口关闭保护 | 在 Windows 构建程序中临时修改键盘轮询率，关闭时选择“取消”后窗口与脏标保留，再次关闭并选择“放弃修改”后进程正常退出；验收文件 SHA-256 保持不变。官方客户端及设备仍未发现。 |

**Goal:** 构建一款基于 Tauri v2 + Rust 的离线桌面图形化编辑器，能够通用解析、可视化编辑并重新签名导出 Razer Synapse 4 全系列设备的 `.synapse4` 配置文件，且以“无限画布正交折线树 + 0.01 精度动态灵敏度曲线编辑器 + 顶部悬浮校验/LUT 弹层 + 右上折页原始 JSON”作为核心交互。

**Architecture:** 采用 **Rust Workspace + Tauri v2 + React 19 / TypeScript** 分层架构。核心算法独立为纯 Rust crate（`crates/synapse4-core`），统一承接 `.synapse4` 解析、Base64 UTF-8 编解码、规范化 JSON 排序 + MD5 签名、Fritsch-Carlson 单调三次样条与 250 点硬件 LUT 重算，并直接以 `fixtures/synapse4/` 真实样本作为回归测试基准；`src-tauri` 负责文件 I/O、自动备份、`.synapse4` 文件关联与 IPC Command 封装；`src/` 前端按原型 v2 的交互模型实现零冗余顶栏、全屏正交折线树画布、曲线弹窗、通用节点抽屉、顶部悬浮弹层与折页 JSON 视图。

**Tech Stack:**
- **桌面壳与后端**：Tauri v2、Rust 1.98+（Cargo Workspace）、`serde` / `serde_json`、`base64`、`md5`、`thiserror`、`tauri-plugin-dialog`、`tauri-plugin-fs`、`tauri-plugin-opener`
- **前端**：Vite 6、React 19、TypeScript 5、Zustand（状态管理与撤销栈）、Vitest + Testing Library（前端单测）
- **交互参考原型**：[docs/prototypes/v2-canvas-tree/index.html](../prototypes/v2-canvas-tree/index.html)
- **真实回归样本**：[fixtures/synapse4/](../../fixtures/synapse4/)

---

## 一、已验证领域规范（不可违背的不变量）

所有实现必须严格遵守以下经真实样本验证过的协议不变量：

1. **`.synapse4` 外层封装结构**：UTF-8 JSON 对象 `{ productId, deviceName, category, profiles: [{ name, payload, hash }], macros }`，保留所有未知外层键（`#[serde(flatten)]`），不得在读写往返中丢失字段。
2. **Profile `payload` 编解码**：标准 Base64 编码的 UTF-8 JSON 字符串。解码后既包含已知驱动字段，也可能包含任意未见过设备的新字段；解析层必须以通用 `serde_json::Value` 保留全量树结构，**严禁因反序列化强类型 struct 而丢弃未知字段**。
3. **`profile.hash` 签名算法（7/7 样本实测 100% 匹配）**：
   - 规则：`md5(stable_stringify(profile_json))`
   - `stable_stringify`：对所有 JSON Object 递归按键名 UTF-8/码点字典序升序排列，紧凑输出（无空白），中文与 Unicode 字符原样输出 UTF-8（不做 `\uXXXX` 转义），整数/浮点按标准 JSON 序列化。
   - 输出：小写 32 位十六进制 MD5 字符串。
4. **动态灵敏度曲线算法（1000/1000 采样点 IEEE-754 比特级一致）**：
   - 插值模型：Fritsch-Carlson Monotone Cubic Spline（`f64`），端点斜率采用单侧三点公式 `end_slope(h0, h1, d0, d1)`。
   - 250 点硬件 LUT 生成：按 `x_k = (k * last_x) / 999.0`（`k = 0..=999`）均匀采样 1000 点；对整数速度 `speed = 1..=250`，顺序扫描取首个满足 `x_k.round() == speed as f64`（注意：JS `Math.round` 对非负数与 Rust `(x + 0.5).floor()` 一致；`x >= 0` 时需匹配 JS 语义，避免 `f64::round` 差异）的 `y_k`，若 `speed > last_x` 则保持末端平台值。
   - 编辑精度规则：原始导入时保留原始值用于「原文件参考对比」和「含浮点误差」标记；用户拖拽或手动输入点位时统一吸附并保存为 **2 位小数（`0.01`）**，并实时重算 250 点 `customSensorAccelerations` 与 `hash`。
   - 官方内置预设（`mode`）：`0` 经典、`1` 自然、`2` 跳跃、`3` 自定义。
5. **可视化配色与无障碍规范（已通过 `dataviz` 校验器）**：
   - 深色画布表层 `#191919`：`--series-1: #338ced`（当前曲线），`--series-2: #e76624`（原曲线参考）。
   - 浅色画布表层 `#ffffff`：`--series-1: #257de0`（当前曲线），`--series-2: #f47230`（原曲线参考）。
   - 禁止使用红/绿作为同图双曲线配色（deutan 色觉障碍 ΔE 仅 3.2 不达标）；文本始终使用中性墨色 token，不用序列色染文字。

---

## 二、最终项目目录结构规划

```text
synapse4-editor/
├── .gitignore
├── README.md
├── Cargo.toml                                # Cargo Workspace（包含 crates/synapse4-core 与 src-tauri）
├── package.json                              # 前端与 Tauri CLI 脚本（pnpm 管理）
├── pnpm-lock.yaml
├── tsconfig.json
├── vite.config.ts
├── index.html
│
├── fixtures/                                 # 真实 .synapse4 样本与驱动截图（直接供 Rust/前端回归测试使用）
│   └── synapse4/
│       ├── mouse/
│       │   ├── v3p_1600×0.175.synapse4
│       │   ├── v3p_1600×0.175.png
│       │   ├── v3p_1600×0.225.synapse4
│       │   └── v3p_1600×0.225.png
│       └── keyboard/
│           └── Huntsman V3 HE Magnetic 8KHz.synapse4
│
├── docs/
│   ├── plans/
│   │   └── 2026-12-01-tauri-synapse4-editor.md   # 本开发计划文档
│   └── prototypes/
│       ├── v1-three-pane/                    # 原型 v1 归档（三栏方案）
│       │   ├── index.html
│       │   └── screenshots/
│       └── v2-canvas-tree/                   # 原型 v2 定稿（画布折线树 + 悬浮弹层 + 折页 JSON）
│           ├── index.html
│           └── screenshots/
│
├── crates/
│   └── synapse4-core/                        # 纯 Rust 核心协议与算法库（零 UI/Tauri 依赖，可独立单测与复用）
│       ├── Cargo.toml
│       ├── src/
│       │   ├── lib.rs                        # 公共导出
│       │   ├── error.rs                      # CoreError 统一错误定义
│       │   ├── model.rs                      # Synapse4Document / RawProfile / DecodedProfile / CurvePoint
│       │   ├── canonical.rs                  # 递归键排序紧凑 JSON 序列化 + MD5 计算与校验
│       │   ├── codec.rs                      # .synapse4 解析、Base64 编解码、无损回写与重签名
│       │   ├── spline.rs                     # Fritsch-Carlson 单调三次样条、1000→250 LUT、官方预设、0.01 规整
│       │   └── taxonomy.rs                   # 真实雷蛇驱动分类表、已知设备 PID 映射、字段元信息字典
│       └── tests/
│           └── fixtures_regression.rs        # 基于 fixtures/synapse4/ 全量样本的 Hash(7/7) & LUT(1000/1000) 回归测试
│
├── src-tauri/                                # Tauri v2 桌面运行时与原生系统能力
│   ├── Cargo.toml
│   ├── build.rs
│   ├── tauri.conf.json                       # 窗口尺寸、标题、.synapse4 文件关联、打包配置
│   ├── capabilities/
│   │   └── default.json                      # 最小权限声明（dialog/fs/window）
│   ├── icons/                                # 应用图标集
│   └── src/
│       ├── main.rs                           # Windows release 隐藏控制台入口
│       ├── lib.rs                            # Tauri Builder、插件注册、命令行启动路径捕获
│       ├── commands/
│       │   ├── mod.rs
│       │   ├── document.rs                   # open_file / save_file / export_file / verify_document / get_startup_file
│       │   └── curve.rs                      # compute_curve_lut / normalize_curve_points / get_curve_presets
│       └── services/
│           ├── mod.rs
│           └── backup.rs                     # 覆盖保存前自动生成 .bak 备份（可配置）
│
└── src/                                      # React + TypeScript 前端应用
    ├── main.tsx
    ├── App.tsx                               # 极简 Shell：Topbar + Stage（Canvas ⇄ Fold JSON）+ Floating Layer
    ├── styles/
    │   ├── tokens.css                        # 深/浅双主题与 dataviz 校验配色变量
    │   └── global.css                        # 布局、按钮、卡片、折页过渡与弹层基础样式
    ├── types/
    │   └── synapse4.ts                       # 与 Rust serde 对齐的 TypeScript 类型契约
    ├── api/
    │   └── tauri.ts                          # 类型安全的 invoke 封装（含浏览器开发态 fallback）
    ├── domain/
    │   ├── taxonomy.ts                       # 驱动分类分组逻辑、字段摘要与通用兜底分类
    │   ├── treeLayout.ts                     # 正交折线树层级构建、子树高度测量与坐标排布
    │   └── jsonPath.ts                       # 不可变路径读写、Diff 键计算与精度噪声检测
    ├── store/
    │   └── useEditorStore.ts                 # Zustand 全局状态：文档、原始快照、Undo/Redo、相机、弹层、编辑态
    ├── hooks/
    │   ├── useKeyboardShortcuts.ts           # Ctrl+O / Ctrl+S / Ctrl+Z / Ctrl+Y / Ctrl+K / Esc
    │   └── useFileDrop.ts                    # Tauri 原生文件拖拽打开
    └── components/
        ├── topbar/
        │   ├── Topbar.tsx                    # 48px 极简顶栏：文件、Profile 胶囊、视图切换、悬浮图标按钮、导出
        │   └── ProfilePills.tsx              # Profile 切换胶囊与脏状态圆点
        ├── canvas/
        │   ├── InfiniteCanvas.tsx            # 平移/缩放容器、滚轮以鼠标为中心缩放、HUD 缩放与适配按钮
        │   ├── OrthogonalEdges.tsx           # SVG 圆角正交折线渲染层（高亮当前编辑链路）
        │   ├── TreeNodeCard.tsx              # Root / Category / Field / Curve 四类节点卡片与 +/− 折叠按钮
        │   └── MiniCurveSparkline.tsx        # 动态灵敏度节点内嵌实时 SVG 缩略曲线
        ├── editors/
        │   ├── CurveEditorModal.tsx          # 居中浮层：模式切换、模板套用、0.01 一键规整、点位增删
        │   ├── CurveChartSvg.tsx             # 交互式 SVG 曲线（0.01 拖拽吸附、原曲线对比、十字准星 Tooltip、XY 缩放）
        │   ├── CurvePointsTable.tsx          # 0.01 手动精确数值输入表与原始浮点误差标注
        │   ├── DpiStagesDrawer.tsx           # 右侧滑出：DPI 多档位专用编辑器
        │   └── GenericNodeDrawer.tsx         # 右侧滑出：全产品线通用递归 JSON 节点表单编辑器
        ├── popovers/
        │   ├── PopoverHost.tsx               # 顶栏悬浮弹层定位与点击外部关闭管理
        │   ├── SearchPopover.tsx             # 搜索中英文/字段名并自动展开居中定位到画布节点
        │   ├── HashVerifyPopover.tsx         # 设备属性、当前/原始 MD5 签名比对、已修改字段列表
        │   └── LutTablePopover.tsx           # 250 点硬件 LUT 查找表（当前值、原文件值、差值）
        └── json-fold/
            ├── FoldCornerToggle.tsx          # 右上角掀页折角按钮
            └── RawJsonSheet.tsx              # 折页切换全屏原始 JSON 编辑器（当前 Profile 可编辑 / 外层封装预览）
```

---

## 三、分阶段详细实施任务清单

### Phase 1：Workspace 脚手架与纯 Rust 核心库（`crates/synapse4-core`）

> 目标：在写任何 UI 之前，先把 `.synapse4` 协议编解码、MD5 签名和 250 点样条算法用 Rust 实现并用真实样本 100% 锁死回归。

#### Task 1: 初始化 Cargo Workspace 与 `synapse4-core` 基础结构

**Files:**
- Create: `Cargo.toml`
- Create: `crates/synapse4-core/Cargo.toml`
- Create: `crates/synapse4-core/src/lib.rs`
- Create: `crates/synapse4-core/src/error.rs`
- Create: `crates/synapse4-core/src/model.rs`

- [x] **Step 1: 创建根 `Cargo.toml`（Workspace 定义）**

```toml
[workspace]
resolver = "2"
members = [
  "crates/synapse4-core",
  "src-tauri",
]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "MIT"
```

- [x] **Step 2: 创建 `crates/synapse4-core/Cargo.toml`**

```toml
[package]
name = "synapse4-core"
version.workspace = true
edition.workspace = true

[dependencies]
base64 = "0.22"
md-5 = "0.10"
serde = { version = "1", features = ["derive"] }
serde_json = { version = "1", features = ["preserve_order"] }
thiserror = "2"
```

> 说明：启用 `serde_json` 的 `preserve_order` 特性，确保解码后再编码时尽量保持原始键顺序，仅在计算 `hash` 时按规范排序。

- [x] **Step 3: 定义 `CoreError`（`crates/synapse4-core/src/error.rs`）与数据模型（`crates/synapse4-core/src/model.rs`）**

```rust
// crates/synapse4-core/src/error.rs
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("外层 .synapse4 JSON 解析失败: {0}")]
    InvalidOuterJson(#[from] serde_json::Error),
    #[error("Profile[{index}] Base64 解码失败: {source}")]
    InvalidBase64 {
        index: usize,
        #[source]
        source: base64::DecodeError,
    },
    #[error("Profile[{index}] payload 不是合法 UTF-8: {source}")]
    InvalidUtf8 {
        index: usize,
        #[source]
        source: std::string::FromUtf8Error,
    },
    #[error("Profile[{index}] payload JSON 解析失败: {source}")]
    InvalidPayloadJson {
        index: usize,
        #[source]
        source: serde_json::Error,
    },
    #[error("曲线控制点数量无效（至少 2 个，实际 {0} 个）")]
    InvalidCurvePoints(usize),
}
```

```rust
// crates/synapse4-core/src/model.rs
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RawProfileEntry {
    pub name: String,
    pub payload: String,
    pub hash: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RawSynapse4File {
    pub product_id: u64,
    #[serde(default)]
    pub device_name: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub profiles: Vec<RawProfileEntry>,
    #[serde(default)]
    pub macros: Value,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DecodedProfile {
    pub name: String,
    pub original_hash: String,
    pub computed_hash: String,
    pub hash_valid: bool,
    pub data: Value,
    #[serde(default)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DecodedDocument {
    pub product_id: u64,
    pub device_name: String,
    pub category: String,
    pub profiles: Vec<DecodedProfile>,
    pub macros: Value,
    #[serde(default)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct CurvePoint {
    pub x: f64,
    pub y: f64,
}
```

- [x] **Step 4: 验证单 crate 编译通过**

Run: `cargo check -p synapse4-core`
Expected: 编译成功无 error（若 `src-tauri` 尚未建，可先暂不将其列入 workspace `members`，到 Task 5 再加入）。

---

#### Task 2: 实现规范化 JSON 序列化与 MD5 签名校验（`canonical.rs`）

**Files:**
- Create: `crates/synapse4-core/src/canonical.rs`
- Modify: `crates/synapse4-core/src/lib.rs`
- Test: `crates/synapse4-core/src/canonical.rs`（内置单元测试）

- [x] **Step 1: 编写失败测试（验证递归排序、UTF-8 中文原样输出、整数/浮点与真实样本 MD5 一致）**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn sorts_nested_object_keys_recursively_without_escaping_utf8() {
        let v = json!({
            "z": 1,
            "a": { "d": "游戏", "b": [2, 1] }
        });
        assert_eq!(
            stable_stringify(&v),
            r#"{"a":{"b":[2,1],"d":"游戏"},"z":1}"#
        );
    }

    #[test]
    fn computes_lowercase_hex_md5() {
        let v = json!({"b": 2, "a": 1});
        let h = compute_profile_hash(&v);
        assert_eq!(h.len(), 32);
        assert!(h.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
    }
}
```

- [x] **Step 2: 实现 `stable_stringify` 与 `compute_profile_hash`**

```rust
use md5::{Digest, Md5};
use serde_json::Value;

pub fn stable_stringify(value: &Value) -> String {
    let mut out = String::new();
    write_canonical(value, &mut out);
    out
}

fn write_canonical(value: &Value, out: &mut String) {
    match value {
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {
            out.push_str(&serde_json::to_string(value).expect("primitive json serialization"));
        }
        Value::Array(items) => {
            out.push('[');
            for (idx, item) in items.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                write_canonical(item, out);
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for (idx, key) in keys.into_iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(key).expect("string key serialization"));
                out.push(':');
                write_canonical(&map[key], out);
            }
            out.push('}');
        }
    }
}

pub fn compute_profile_hash(profile_data: &Value) -> String {
    let canonical = stable_stringify(profile_data);
    let digest = Md5::digest(canonical.as_bytes());
    let mut hex = String::with_capacity(32);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{:02x}", b);
    }
    hex
}
```

> **实现注意**：JavaScript 中整值浮点（如 `1.0`）序列化为 `1`，而 Rust `serde_json::Number::from_f64(1.0)` 会序列化为 `1.0`。编码或从前端传入 `CurvePoint` 时，须将整数值规范为 `serde_json::Number::from(i64)` 或与 JS `JSON.stringify` 保持一致，避免 hash 差异。在 `canonical.rs` 补充对应单测覆盖 `1.0` vs `1`。

- [x] **Step 3: 运行测试确认通过**

Run: `cargo test -p synapse4-core canonical`
Expected: `test result: ok`

---

#### Task 3: 实现 `.synapse4` 编解码与无损回写（`codec.rs`）

**Files:**
- Create: `crates/synapse4-core/src/codec.rs`
- Modify: `crates/synapse4-core/src/lib.rs`
- Create: `crates/synapse4-core/tests/fixtures_regression.rs`

- [x] **Step 1: 编写基于 `fixtures/synapse4/` 全部 3 个文件共 7 个 Profile 的回归测试**

```rust
// crates/synapse4-core/tests/fixtures_regression.rs
use std::path::PathBuf;
use synapse4_core::codec::{decode_synapse4_str, encode_synapse4_pretty};

fn fixture_paths() -> Vec<PathBuf> {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/synapse4");
    vec![
        base.join("mouse/v3p_1600×0.175.synapse4"),
        base.join("mouse/v3p_1600×0.225.synapse4"),
        base.join("keyboard/Huntsman V3 HE Magnetic 8KHz.synapse4"),
    ]
}

#[test]
fn all_real_fixture_profiles_pass_md5_verification_7_of_7() {
    let mut total_profiles = 0usize;
    for path in fixture_paths() {
        let raw = std::fs::read_to_string(&path).expect("read fixture");
        let doc = decode_synapse4_str(&raw).expect("decode fixture");
        for profile in &doc.profiles {
            assert!(
                profile.hash_valid,
                "Hash mismatch in {:?} / {}: expected {}, got {}",
                path, profile.name, profile.original_hash, profile.computed_hash
            );
            total_profiles += 1;
        }
        // Round-trip re-encode & re-decode
        let encoded = encode_synapse4_pretty(&doc).expect("re-encode");
        let reparsed = decode_synapse4_str(&encoded).expect("re-decode");
        assert_eq!(reparsed.profiles.len(), doc.profiles.len());
        for (a, b) in doc.profiles.iter().zip(reparsed.profiles.iter()) {
            assert_eq!(a.computed_hash, b.computed_hash);
            assert!(b.hash_valid);
        }
    }
    assert_eq!(total_profiles, 7);
}
```

- [x] **Step 2: 实现 `decode_synapse4_str` 与 `encode_synapse4_pretty` / `encode_synapse4_compact`**

```rust
// crates/synapse4-core/src/codec.rs
use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde_json::Value;

use crate::canonical::compute_profile_hash;
use crate::error::CoreError;
use crate::model::{DecodedDocument, DecodedProfile, RawProfileEntry, RawSynapse4File};

pub fn decode_synapse4_str(content: &str) -> Result<DecodedDocument, CoreError> {
    let raw: RawSynapse4File = serde_json::from_str(content)?;
    let mut profiles = Vec::with_capacity(raw.profiles.len());

    for (index, entry) in raw.profiles.into_iter().enumerate() {
        let bytes = STANDARD
            .decode(entry.payload.as_bytes())
            .map_err(|source| CoreError::InvalidBase64 { index, source })?;
        let text = String::from_utf8(bytes)
            .map_err(|source| CoreError::InvalidUtf8 { index, source })?;
        let data: Value = serde_json::from_str(&text)
            .map_err(|source| CoreError::InvalidPayloadJson { index, source })?;
        let computed_hash = compute_profile_hash(&data);
        let hash_valid = computed_hash.eq_ignore_ascii_case(&entry.hash);

        profiles.push(DecodedProfile {
            name: entry.name,
            original_hash: entry.hash,
            computed_hash,
            hash_valid,
            data,
            extra: entry.extra,
        });
    }

    Ok(DecodedDocument {
        product_id: raw.product_id,
        device_name: raw.device_name,
        category: raw.category,
        profiles,
        macros: raw.macros,
        extra: raw.extra,
    })
}

pub fn to_raw_file(doc: &DecodedDocument) -> Result<RawSynapse4File, CoreError> {
    let mut profiles = Vec::with_capacity(doc.profiles.len());
    for profile in &doc.profiles {
        let name = profile
            .data
            .get("name")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| profile.name.clone());
        let json_str = serde_json::to_string(&profile.data)?;
        let payload = STANDARD.encode(json_str.as_bytes());
        let hash = compute_profile_hash(&profile.data);
        profiles.push(RawProfileEntry {
            name,
            payload,
            hash,
            extra: profile.extra.clone(),
        });
    }

    Ok(RawSynapse4File {
        product_id: doc.product_id,
        device_name: doc.device_name.clone(),
        category: doc.category.clone(),
        profiles,
        macros: doc.macros.clone(),
        extra: doc.extra.clone(),
    })
}

pub fn encode_synapse4_pretty(doc: &DecodedDocument) -> Result<String, CoreError> {
    let raw = to_raw_file(doc)?;
    Ok(serde_json::to_string_pretty(&raw)?)
}
```

- [x] **Step 3: 运行回归测试验证 7/7 全部通过**

Run: `cargo test -p synapse4-core --test fixtures_regression`
Expected: `1 passed; 0 failed`（覆盖小鼠 2 个文件 4 个 Profile + 键盘 1 个文件 3 个 Profile）

---

#### Task 4: 实现 Fritsch-Carlson 单调三次样条、250 点 LUT 与 0.01 规整（`spline.rs`）

**Files:**
- Create: `crates/synapse4-core/src/spline.rs`
- Modify: `crates/synapse4-core/src/lib.rs`
- Modify: `crates/synapse4-core/tests/fixtures_regression.rs`

- [x] **Step 1: 在 `fixtures_regression.rs` 增加 1000/1000 采样点比特级一致性测试**

```rust
#[test]
fn dynamic_sensitivity_lut_matches_fixtures_bit_for_bit() {
    use synapse4_core::model::CurvePoint;
    use synapse4_core::spline::compute_lut_250;

    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/synapse4/mouse");
    let mut checked_samples = 0usize;

    for name in ["v3p_1600×0.175.synapse4", "v3p_1600×0.225.synapse4"] {
        let raw = std::fs::read_to_string(base.join(name)).expect("read mouse fixture");
        let doc = decode_synapse4_str(&raw).expect("decode mouse fixture");
        for profile in &doc.profiles {
            let ds = &profile.data["dynamicSensitivity"];
            let points: Vec<CurvePoint> =
                serde_json::from_value(ds["points"].clone()).expect("parse points");
            let expected: Vec<f64> = serde_json::from_value(
                ds["customSensorAccelerations"].clone(),
            )
            .expect("parse accelerations");

            let actual = compute_lut_250(&points).expect("compute lut");
            assert_eq!(actual.len(), 250);
            for (i, (a, e)) in actual.iter().zip(expected.iter()).enumerate() {
                assert_eq!(
                    a.to_bits(),
                    e.to_bits(),
                    "{} / {} speed {}: actual={} expected={}",
                    name, profile.name, i + 1, a, e
                );
                checked_samples += 1;
            }
        }
    }
    assert_eq!(checked_samples, 1000);
}
```

- [x] **Step 2: 实现 `crates/synapse4-core/src/spline.rs`**

```rust
use serde::Serialize;

use crate::error::CoreError;
use crate::model::CurvePoint;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurvePreset {
    pub mode: u8,
    pub id: &'static str,
    pub label: &'static str,
    pub points: Vec<CurvePoint>,
}

pub fn official_presets() -> Vec<CurvePreset> {
    vec![
        CurvePreset {
            mode: 0,
            id: "classic",
            label: "经典",
            points: vec![
                CurvePoint { x: 0.0, y: 1.0 },
                CurvePoint { x: 20.0, y: 1.1 },
                CurvePoint { x: 40.0, y: 1.2 },
                CurvePoint { x: 70.0, y: 1.35 },
                CurvePoint { x: 100.0, y: 1.5 },
            ],
        },
        CurvePreset {
            mode: 1,
            id: "natural",
            label: "自然",
            points: vec![
                CurvePoint { x: 0.0, y: 1.0 },
                CurvePoint { x: 11.0, y: 1.45 },
                CurvePoint { x: 20.0, y: 1.5 },
                CurvePoint { x: 35.0, y: 1.5 },
                CurvePoint { x: 100.0, y: 1.5 },
            ],
        },
        CurvePreset {
            mode: 2,
            id: "jump",
            label: "跳跃",
            points: vec![
                CurvePoint { x: 0.0, y: 1.0 },
                CurvePoint { x: 9.0, y: 1.0 },
                CurvePoint { x: 21.0, y: 1.5 },
                CurvePoint { x: 24.0, y: 1.5 },
                CurvePoint { x: 100.0, y: 1.5 },
            ],
        },
    ]
}

pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn normalize_points_2dp(points: &[CurvePoint]) -> Vec<CurvePoint> {
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a.x.total_cmp(&b.x));
    sorted
        .into_iter()
        .enumerate()
        .map(|(i, p)| CurvePoint {
            x: if i == 0 { 0.0 } else { round2(p.x).clamp(0.01, 350.0) },
            y: round2(p.y).clamp(0.10, 5.00),
        })
        .collect()
}

fn sign_zero(v: f64) -> i8 {
    if v > 0.0 { 1 } else if v < 0.0 { -1 } else { 0 }
}

fn end_slope(h0: f64, h1: f64, d0: f64, d1: f64) -> f64 {
    let s = ((2.0 * h0 + h1) * d0 - h0 * d1) / (h0 + h1);
    if sign_zero(s) != sign_zero(d0) {
        return 0.0;
    }
    if sign_zero(d0) != sign_zero(d1) && s.abs() > (3.0 * d0).abs() {
        return 3.0 * d0;
    }
    s
}

/// 匹配 JS Math.round(x) 对非负数的语义（半值向 +∞ 舍入）
fn js_round_non_negative(x: f64) -> f64 {
    (x + 0.5).floor()
}

pub struct MonotoneCubicSpline {
    xs: Vec<f64>,
    ys: Vec<f64>,
    c0: Vec<f64>,
    c1: Vec<f64>,
    c2: Vec<f64>,
    c3: Vec<f64>,
}

impl MonotoneCubicSpline {
    pub fn new(points: &[CurvePoint]) -> Result<Self, CoreError> {
        if points.len() < 2 {
            return Err(CoreError::InvalidCurvePoints(points.len()));
        }
        let mut pts = points.to_vec();
        pts.sort_by(|a, b| a.x.total_cmp(&b.x));
        let n = pts.len();
        let xs: Vec<f64> = pts.iter().map(|p| p.x).collect();
        let ys: Vec<f64> = pts.iter().map(|p| p.y).collect();

        let mut h = Vec::with_capacity(n - 1);
        let mut d = Vec::with_capacity(n - 1);
        for i in 0..n - 1 {
            let hi = (xs[i + 1] - xs[i]).max(1e-9);
            h.push(hi);
            d.push((ys[i + 1] - ys[i]) / hi);
        }

        let mut t = vec![0.0; n];
        if n == 2 {
            t[0] = d[0];
            t[1] = d[0];
        } else {
            for i in 1..n - 1 {
                if d[i - 1].abs() < f64::EPSILON
                    || d[i].abs() < f64::EPSILON
                    || sign_zero(d[i]) != sign_zero(d[i - 1])
                {
                    t[i] = 0.0;
                } else {
                    let w1 = 2.0 * h[i] + h[i - 1];
                    let w2 = h[i] + 2.0 * h[i - 1];
                    t[i] = (w1 + w2) / (w1 / d[i - 1] + w2 / d[i]);
                }
            }
            t[0] = end_slope(h[0], h[1], d[0], d[1]);
            t[n - 1] = end_slope(h[n - 2], h[n - 3], d[n - 2], d[n - 3]);
        }

        let mut c0 = Vec::with_capacity(n - 1);
        let mut c1 = Vec::with_capacity(n - 1);
        let mut c2 = Vec::with_capacity(n - 1);
        let mut c3 = Vec::with_capacity(n - 1);
        for i in 0..n - 1 {
            c0.push(ys[i]);
            c1.push(t[i]);
            c2.push((3.0 * (ys[i + 1] - ys[i]) / h[i] - 2.0 * t[i] - t[i + 1]) / h[i]);
            c3.push((2.0 * (ys[i] - ys[i + 1]) / h[i] + t[i] + t[i + 1]) / (h[i] * h[i]));
        }

        Ok(Self { xs, ys, c0, c1, c2, c3 })
    }

    pub fn eval(&self, x: f64) -> f64 {
        let n = self.xs.len();
        if x <= self.xs[0] {
            return self.ys[0];
        }
        if x >= self.xs[n - 1] {
            return self.ys[n - 1];
        }
        let mut seg = 0usize;
        for i in (0..n - 1).rev() {
            if x >= self.xs[i] {
                seg = i;
                break;
            }
        }
        let dx = x - self.xs[seg];
        self.c0[seg] + dx * (self.c1[seg] + dx * (self.c2[seg] + dx * self.c3[seg]))
    }
}

pub fn compute_lut_250(points: &[CurvePoint]) -> Result<Vec<f64>, CoreError> {
    let spline = MonotoneCubicSpline::new(points)?;
    let last_x = *spline.xs.last().unwrap();
    let mut dense = Vec::with_capacity(1000);
    for k in 0..1000 {
        let x = (k as f64 * last_x) / 999.0;
        dense.push((x, spline.eval(x)));
    }
    let mut out = vec![0.0; 250];
    let mut last = spline.ys[0];
    for speed in 1..=250usize {
        let target = speed as f64;
        for &(xk, yk) in &dense {
            if js_round_non_negative(xk) == target {
                last = yk;
                break;
            }
            if xk > target {
                break;
            }
        }
        out[speed - 1] = last;
    }
    Ok(out)
}
```

- [x] **Step 3: 运行全部核心库测试**

Run: `cargo test -p synapse4-core`
Expected: `fixtures_regression` 中 7/7 Hash + 1000/1000 采样点比特级精确通过。

---

### Phase 2：Tauri v2 桌面外壳与 IPC 契约（`src-tauri` + Vite/React）

> 目标：搭建可启动的 Tauri v2 + React + TypeScript 桌面应用骨架，打通 Rust 命令、文件打开/保存/自动备份、拖拽文件与 `.synapse4` 命令行启动参数。

#### Task 5: 初始化前端工程（Vite + React 19 + TypeScript + Zustand）与 Tauri v2 壳

**Files:**
- Create: `package.json`
- Create: `tsconfig.json`
- Create: `vite.config.ts`
- Create: `index.html`
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/build.rs`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/capabilities/default.json`
- Create: `src-tauri/src/main.rs`
- Create: `src-tauri/src/lib.rs`

- [x] **Step 1: 配置 `package.json` 依赖与脚本**
  - 前端依赖：`react`, `react-dom`, `zustand`, `@tauri-apps/api`, `@tauri-apps/plugin-dialog`, `lucide-react`
  - 开发依赖：`@tauri-apps/cli`, `vite`, `@vitejs/plugin-react`, `typescript`, `vitest`, `@testing-library/react`, `jsdom`
  - 脚本：`dev`、`build`、`test`、`tauri`
- [x] **Step 2: 配置 `src-tauri/tauri.conf.json`**
  - 窗口默认 `1280×820`（最小 `960×620`），居中启动，深色背景 `#0e1013` 防白屏闪烁。
  - `bundle.fileAssociations` 注册 `.synapse4` 扩展名（Windows 双击配置文件直接启动本编辑器并传入文件路径）。
- [x] **Step 3: 配置 `src-tauri/capabilities/default.json`**
  - 按最小权限原则仅开启 `core:default`、`dialog:allow-open`、`dialog:allow-save`、`core:window:allow-set-title`。
- [x] **Step 4: 验证构建与空窗口启动**

Run: `pnpm install && cargo check --workspace`
Expected: 前端依赖与 Rust Workspace 全部通过。

---

#### Task 6: 实现 Tauri IPC 命令层与自动备份服务

**Files:**
- Create: `src-tauri/src/services/backup.rs`
- Create: `src-tauri/src/commands/document.rs`
- Create: `src-tauri/src/commands/curve.rs`
- Modify: `src-tauri/src/lib.rs`
- Create: `src/types/synapse4.ts`
- Create: `src/api/tauri.ts`

- [x] **Step 1: 定义前后端一致的 IPC 契约**

| Command 名称 | 入参 | 返回值 | 职责 |
| --- | --- | --- | --- |
| `get_startup_file` | 无 | `Option<String>` | 读取启动时通过命令行/双击关联传入的 `.synapse4` 路径 |
| `open_synapse4_file` | `path: String` | `OpenFileResponse { path, fileName, document }` | 读取 UTF-8 文件并调用 `decode_synapse4_str` |
| `decode_synapse4_content` | `content: String` | `DecodedDocument` | 支持前端拖放或剪贴板导入文本解析 |
| `save_synapse4_file` | `path: String, document: DecodedDocument, createBackup: bool` | `SaveResult { path, profileHashes }` | 若开启备份则写 `.synapse4.bak`，随后以原子临时文件替换写入重签名后的 `.synapse4` |
| `recompute_profile_hash` | `profileData: Value` | `String` | 单 Profile 编辑后实时获取权威 MD5（与 Rust 导出结果 100% 一致） |
| `compute_curve_lut` | `points: Vec<CurvePoint>` | `Vec<f64>` | 计算 250 点硬件 LUT |
| `normalize_curve_points` | `points: Vec<CurvePoint>` | `NormalizedCurveResult { points, lut }` | 0.01 一键规整并返回重算后的 250 点 LUT |
| `get_curve_presets` | 无 | `Vec<CurvePreset>` | 返回官方内置经典/自然/跳跃预设 |

- [x] **Step 2: 编写 `backup.rs` 单元测试**
  - 验证目标文件存在时备份生成 `foo.synapse4.bak` 且内容与原文件一致；
  - 验证写入采用同目录临时文件 + `rename` 原子替换，避免保存中断损坏原配置。
- [x] **Step 3: 编写 `src/api/tauri.ts` 类型封装**
  - 检测 `window.__TAURI_INTERNALS__`，在纯浏览器 `vite dev` 调试时可无缝切换为本地样本读取（便于脱离打包快速调样式）。

---

### Phase 3：状态层、正交折线树布局与画布引擎（`src/domain` + `src/store` + `src/components/canvas`）

> 目标：将原型 v2 验证通过的无限画布 + 正交圆角折线树以清晰、可测的模块拆解并工程化。

#### Task 7: 实现驱动分类字典与通用兜底模型（`src/domain/taxonomy.ts`）

**Files:**
- Create: `src/domain/taxonomy.ts`
- Test: `src/domain/__tests__/taxonomy.test.ts`

- [x] **Step 1: 定义真实雷蛇驱动分类分组与字段字典**
  - 一级分类：`performance`（性能与传感）、`keys`（按键与自定义）、`lighting`（灯光与指示灯）、`power`（电源与节能）、`meta`（配置元数据）、`extended`（其他扩展配置——自动收纳任何未知新设备的未收录顶层键，永不漏显示）。
  - 已知设备 PID 表（如 `192` Viper V3 Pro、`746` Huntsman V3 HE Magnetic TKL 8KHz），未知 PID 回退为 `doc.deviceName || "Razer #<productId>"`。
  - 字段摘要函数 `summarizeField(key, value)`：针对 `dpi`、`dpiStages`、`rotation`、`inGamePollingRate`、`actuationPoint`、`snapTap`、`brightness`、`bottomDeadzone` 提供人类可读摘要，未知对象/数组返回 `N 字段` / `N 项`。
- [x] **Step 2: 单元测试覆盖未知设备字段自动落入 `extended` 分组且不报错**

Run: `pnpm test src/domain/__tests__/taxonomy.test.ts`
Expected: PASS

---

#### Task 8: 实现正交折线树布局算法（`src/domain/treeLayout.ts`）

**Files:**
- Create: `src/domain/treeLayout.ts`
- Test: `src/domain/__tests__/treeLayout.test.ts`

- [x] **Step 1: 抽离纯函数 `buildTreeHierarchy`、`layoutOrthogonalTree` 与 `roundedOrthogonalPath`**
  - 节点类型：`root`（`224×72`）、`category`（`156×40`）、`curve`（`248×104`，含内嵌迷你曲线）、`field`（`214×52`）。
  - 支持任意深度嵌套对象/数组展开至第 4 层（超过 12 项数组改为点击后在右侧抽屉分页/滚动编辑，避免画布节点爆炸）。
  - 递归测量每棵子树高度 `_subH`，父节点垂直居中于其直接子节点组，水平间距 `H_GAP = 64`，同类垂直间距 `V_GAP = 14`，分类间距 `GRP_GAP = 24`。
  - `roundedOrthogonalPath(x1, y1, x2, y2)` 生成带 `r <= 8` 二次贝塞尔圆角的正交折线 SVG path。
- [x] **Step 2: 单元测试验证节点无重叠、折叠后子节点正确裁剪、折线路径端点与节点锚点精确对齐**

Run: `pnpm test src/domain/__tests__/treeLayout.test.ts`
Expected: PASS

---

#### Task 9: 实现 Zustand 编辑器状态与撤销/重做栈（`src/store/useEditorStore.ts`）

**Files:**
- Create: `src/domain/jsonPath.ts`
- Create: `src/store/useEditorStore.ts`
- Test: `src/store/__tests__/useEditorStore.test.ts`

- [x] **Step 1: 设计状态结构与不可变更新流**
  - 核心状态：`filePath`、`fileName`、`document`、`originalDocument`（不可变快照用于 Diff/对比/一键还原）、`activeProfileIdx`、`dirtyProfileFlags`、`undoStack` / `redoStack`（最多保留 50 步 Profile 快照）。
  - 视图状态：`viewMode`（`'canvas' | 'json'`）、`jsonScope`（`'profile' | 'outer'`）、`openPopover`（`'search' | 'hash' | 'lut' | null`）、`activeEditor`（`{ type: 'curve' | 'dpi' | 'generic', path } | null`）、`expandedTreeIds`、`camera: { x, y, scale }`、`theme: 'dark' | 'light'`。
  - 所有编辑动作统一经过 `commitProfileMutation(mutator)`：推入撤销栈 → 更新当前 Profile → 异步/防抖同步调用 Rust `recompute_profile_hash` 更新权威 MD5。
- [x] **Step 2: 单测覆盖字段修改、撤销/重做、Profile 切换与一键还原**

Run: `pnpm test src/store/__tests__/useEditorStore.test.ts`
Expected: PASS

---

#### Task 10: 实现无限画布与折线树视图组件（`src/components/canvas/`）

**Files:**
- Create: `src/styles/tokens.css`
- Create: `src/styles/global.css`
- Create: `src/components/canvas/InfiniteCanvas.tsx`
- Create: `src/components/canvas/OrthogonalEdges.tsx`
- Create: `src/components/canvas/TreeNodeCard.tsx`
- Create: `src/components/canvas/MiniCurveSparkline.tsx`

- [x] **Step 1: 实现 `InfiniteCanvas.tsx`**
  - 鼠标左键拖动空白处平移（`pointerdown/move/up` + `setPointerCapture`）；滚轮围绕鼠标光标所在世界坐标缩放（`0.35×` – `1.8×`）。
  - 左下悬浮 HUD：缩小、缩放百分比、放大、「适配画布」（按当前布局外接矩形自动居中缩放）、「展开全部 / 收起细项」。
  - 点阵底纹背景随主题自动切换。
- [x] **Step 2: 实现 `OrthogonalEdges.tsx` 与 `TreeNodeCard.tsx`**
  - SVG 折线层与节点卡片层共用同一个 `canvasWorld` transform；当前正在编辑或搜索高亮的节点链路以 `--connector-active` 加粗高亮。
  - Root 节点点击打开「属性与 MD5 校验」悬浮弹层；Category 节点点击展开/折叠；`dynamicSensitivity` 卡片内嵌 `MiniCurveSparkline` + 精度状态徽标，点击居中打开曲线编辑器；其他字段卡片标注“通用”徽标（未收录键）并点击滑出右侧抽屉。

---

### Phase 4：动态灵敏度曲线编辑器与通用节点编辑抽屉（`src/components/editors/`）

#### Task 11: 实现动态灵敏度居中曲线编辑器（`0.01` 拖拽 + 手输 + 原曲线对比）

**Files:**
- Create: `src/components/editors/CurveEditorModal.tsx`
- Create: `src/components/editors/CurveChartSvg.tsx`
- Create: `src/components/editors/CurvePointsTable.tsx`

- [x] **Step 1: 实现 `CurveChartSvg.tsx`**
  - 遵循 `dataviz` 规范：
    - 浅/深双套已验证系列色（蓝 `#338ced/#257de0` 为当前曲线，橙 `#e76624/#f47230` 虚线为原文件参考）；
    - 1px 实线网格与整齐刻度（Y 步进 `0.25/0.5/1.0`，X 步进 `15/30/40/50`），`xMax > 250` 时在 `X=250` 绘制硬件 LUT 上限提示线（放置在底部不与曲线末端碰撞）；
    - 控制点半径 `>= 5px` + `2px` 背景色描边环 + `r=14px` 透明大热区；
    - 拖拽过程自动吸附至 `0.01` 精度，锁定 `P0.x = 0`，相邻点保持最小间隔避免交叉，`Y ∈ [0.10, 5.00]`，`X ∈ [0, 350]`；
    - 悬浮十字准星（垂直标线 + 曲线焦点圆点 + 同时展示当前曲线与原文件倍率的 Tooltip）；
    - 支持 `X− / X+ / Y− / Y+` 动态视口缩放与自适应坐标上限。
- [x] **Step 2: 实现 `CurvePointsTable.tsx` 与 `CurveEditorModal.tsx`**
  - 模式切换分段按钮（经典 / 自然 / 跳跃 / 自定义）、内置模板套用下拉、一键规整 `0.01` 按钮、`+ 添加点`（上限 8 点，自动插入最大间距中点）、`原曲线对比` 开关。
  - 坐标表格每行支持 X/Y 两位小数手动精确输入（`step="0.01"`），并显示「0.01 精确」或原始长小数 +「原始浮点」警告徽标；任何修改同步触发 250 点 LUT 重算与画布内嵌迷你曲线刷新。

---

#### Task 12: 实现 DPI 阶段专用抽屉与全产品线通用节点抽屉

**Files:**
- Create: `src/components/editors/DpiStagesDrawer.tsx`
- Create: `src/components/editors/GenericNodeDrawer.tsx`

- [x] **Step 1: 实现 `DpiStagesDrawer.tsx`**
  - 支持多档位开关、激活档位单选、档位可见性复选（自动同步 `count`）、X/Y DPI 编辑与 X/Y 独立开关联动。
- [x] **Step 2: 实现 `GenericNodeDrawer.tsx`**
  - 面向全线雷蛇产品（鼠标、磁轴键盘、耳机、底座等）任意 JSON 子树：
    - `boolean` → 滑动开关；
    - 已知枚举（如 `pollingRate`、`pollingRateWireless`）→ 下拉选择器；
    - `number` → 数值输入（自动识别整数 `step=1` / 浮点 `step=0.01`）；
    - Hex 颜色字符串（`#RRGGBB`）→ 拾色器 + 文本框双绑；
    - `string` / `null` → 文本输入；
    - 嵌套 `object` / `array` → 列表卡片支持下钻编辑与「← 返回上级节点」面包屑返回；
    - 支持对通用数组/对象中项的编辑且不破坏同级未知属性。

---

### Phase 5：极简顶栏、悬浮 Popover、折页原始 JSON 与桌面集成

#### Task 13: 实现极简顶栏与三大顶部悬浮弹层（搜索 / MD5 校验 / 250 点 LUT）

**Files:**
- Create: `src/components/topbar/Topbar.tsx`
- Create: `src/components/topbar/ProfilePills.tsx`
- Create: `src/components/popovers/PopoverHost.tsx`
- Create: `src/components/popovers/SearchPopover.tsx`
- Create: `src/components/popovers/HashVerifyPopover.tsx`
- Create: `src/components/popovers/LutTablePopover.tsx`

- [x] **Step 1: 实现 `Topbar.tsx`**
  - 左侧：品牌标 `S4`、当前文件名/打开文件按钮、Profile 切换胶囊（带未保存修改小黄点）。
  - 中部：`树状画布 | 原始 JSON` 切换胶囊。
  - 右侧：3 个悬浮弹层图标按钮（🔍 搜索 `Ctrl+K`、🛡️ 属性与 MD5 校验带绿/黄状态圆点、📊 250 点 LUT——无动态灵敏度字段的设备自动禁用）+ 主题切换 + 还原修改 + 保存/导出按钮。
- [x] **Step 2: 实现三大悬浮弹层**
  - `SearchPopover`：按中文标签或原始键名实时过滤，点击或回车自动展开所属分类节点、切回画布视图并将该节点平滑居中高亮。
  - `HashVerifyPopover`：展示设备名、类别与十六进制 PID、当前/原始 MD5 对比、校验公式及当前 Profile 已修改键清单。
  - `LutTablePopover`：展示 1–250 counts/ms 硬件查找表（速度、当前乘数、原文件值、差值着色），无障碍表视图替代悬停依赖。

---

#### Task 14: 实现右上角折页切换与原始 JSON 编辑器

**Files:**
- Create: `src/components/json-fold/FoldCornerToggle.tsx`
- Create: `src/components/json-fold/RawJsonSheet.tsx`

- [x] **Step 1: 实现 `FoldCornerToggle.tsx` 与 `RawJsonSheet.tsx`**
  - 右上角 54×54 三角折页按钮，悬停微微翘起（64×64），点击通过 `clip-path: polygon(...)` + `visibility`（无画布半透明残影）在「树状画布」与「原始 JSON」之间切换。
  - JSON 视图支持切换「当前 Profile 解码 JSON（可编辑 + 语法实时校验 + 应用修改重算 MD5）」与「外层 `.synapse4` 封装（只读预览，含实时编码后的 Base64 payload 与重算 hash）」，并提供一键复制按钮。

---

#### Task 15: 桌面级交互完善（快捷键、拖放、窗口标题脏标、打包验收）

**Files:**
- Create: `src/hooks/useKeyboardShortcuts.ts`
- Create: `src/hooks/useFileDrop.ts`
- Modify: `src/App.tsx`

- [x] **Step 1: 绑定快捷键与文件拖放**
  - `Ctrl+O` 打开文件、`Ctrl+S` 原位保存（含备份）、`Ctrl+Shift+S` 另存为导出、`Ctrl+Z` / `Ctrl+Y` 撤销/重做、`Ctrl+K` 打开搜索浮层、`Esc` 逐层关闭浮层/编辑器。
  - Tauri `onDragDropEvent` 监听系统文件拖入，仅接收 `.synapse4` / `.json` 文件，拖拽时显示居中提示遮罩。
  - 窗口标题动态同步：`[文件名] * - synapse4-editor`；存在未保存修改时关闭窗口前弹确认提示。
- [x] **Step 2: 自动化验证与 Windows 打包**
  - [x] 运行 Rust 全量测试：`cargo test --workspace`（11 项通过）
  - [x] 运行前端全量测试与类型检查：`pnpm test && pnpm exec tsc --noEmit`（20 项通过）
  - [x] 生产构建验证：`pnpm tauri build`（Windows NSIS/MSI 安装包与免安装 `.exe` 均生成）
  - **官方客户端真机导入**已按用户决定跳过，导入和设备参数生效由用户自行验证。

---

## 四、里程碑交付节奏

| 阶段 | 交付物 | 验收标准 |
| --- | --- | --- |
| **M1 核心库**（Task 1–4） | `crates/synapse4-core` | `cargo test -p synapse4-core` 通过：7/7 样本 MD5 精确匹配，1000/1000 LUT 采样点比特级一致 |
| **M2 桌面骨架**（Task 5–6） | Tauri v2 + React 工程与 IPC | `pnpm tauri dev` 可启动桌面窗口并读写 `fixtures/synapse4/` 文件 |
| **M3 画布与折线树**（Task 7–10） | 无限画布 + 正交折线树 + 状态撤销栈 | 鼠标/键盘全字段通用展开、平移缩放、节点折叠与迷你曲线显示正常 |
| **M4 编辑器与弹层**（Task 11–14） | 曲线弹窗 + 通用抽屉 + 3 个顶部浮层 + 折页 JSON | 0.01 拖拽与手输实时联动 LUT/MD5，折页切换无残影，未知字段无损编辑 |
| **M5 打包发布**（Task 15） | Windows `.exe` / 安装包 | `pnpm tauri build` 成功。官方客户端导入由用户自行验证。 |
