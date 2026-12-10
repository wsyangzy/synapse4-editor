# synapse4-editor

基于 **Rust + GPUI + gpui-component** 的 Windows 原生桌面编辑器，用于离线查看、编辑和导出 Razer Synapse 4 `.synapse4` 配置文件。桌面界面由 GPUI 直接绘制，不依赖 WebView2 或浏览器运行时。

## 功能

- **驱动式顶部分页**。鼠标菜单为「自定义 / 性能 / 电源 / 校准 / 高级」，键盘菜单为「自定义 / 触发 / 灯光」。设备型号在菜单上方居中，当前页使用绿色胶囊。每页统一纵向滚动，设置卡片在宽窗口中分为双列，较窄窗口中改为单列。工具栏「原始配置」提供全部字段的编辑入口。
- **鼠标性能与高级设置**。性能页提供独立的 X/Y DPI 输入与滑杆、多档位参数、有线/无线/游戏内轮询率和灵敏度匹配。高级页提供动态灵敏度曲线、控制点精调表及鼠标旋转设置。自定义页展示产品按键标签、当前层映射列表与 LED 模式原始编号，电源和校准使用各自分页。
- **键盘自定义与逐键触发**。触发页提供键盘图例、标准与 Hypershift 层切换，支持单选、多选、全选和清空。未保存逐键行程时继承 Profile 默认值，字段缺失时使用 1.2 mm，查看键位不会修改文件。键盘边框内的纵向滑杆从顶部 0.1 mm 到底部 4.0 mm，绿色轨道从上向下填充，编辑时为默认键位生成逐键配置，已有两个原始刻度按每键差值联动平移并限制在有效范围。快速触发支持逐键与多选开关，依据 `rapidTrigger` 对象存在与否读写启用状态，新开启使用 0.4 mm 灵敏度。勾选「独立的上收/下击灵敏度」后显示第二条同类滑杆，连续快速触发使用全局开关。键帽区分已保存行程、快速触发和 SNAP TAP。SNAP TAP 与双键敲击优先支持点击键位后直接按键录入，并转换为 `KEY_*` 配置值；SNAP FLEX 的非空键位结构仍需驱动导出样本确认。自定义页将游戏模式与轮询率、死区并排，WINDOWS 属性与宏中断并排，手柄输入、映射和测试说明合并到默认折叠的整宽区域，顶部提供映射 JSON 入口。
- **配置切换与滚动重绘**。右上角配置组接收点击，切换时保留当前分页、键盘层与选键，刷新目标配置的控件状态。滚动复用只读配置快照与修改状态，原始字段详情按需生成，页面即时显示。
- **实时签名与右侧抽屉工具**：根据曲线控制点重算 250 点硬件采样表与 Profile MD5，右侧滑出抽屉提供 MD5 签名校验与一键复制、250 点采样表浏览、`Ctrl+K` 全局中英文配置检索定位与复杂字段 JSON 编辑。
- **文件安全保护**：支持打开、拖放、保存与导出配置，覆盖保存自动创建 `.bak` 备份，未保存关闭弹出确认对话框。打开配置时点击窗口右上角 × 会关闭配置并返回初始页，在初始页再次点击 × 退出程序。

## 开发

需要 Windows MSVC 工具链与 Windows SDK。Rust 工具链版本由根目录的 `rust-toolchain.toml` 固定。

```powershell
cargo run -p synapse4-editor
cargo run -p synapse4-editor -- fixtures/synapse4/mouse/v3p_1600×0.175.synapse4
```

运行核心库与 GPUI 应用测试：

```powershell
cargo test --workspace
```

## Windows 可执行文件

```powershell
cargo build --release -p synapse4-editor
```

生成的单文件程序位于 `target/release/synapse4-editor.exe`。当前仅构建可执行文件，不生成 NSIS 或 MSI 安装包。运行程序不需要 Rust、Node.js、pnpm 或 WebView2。

应用图标来自 `src-tauri/icons/icon.ico`，当前 GPUI 启动诊断日志写入 `%LOCALAPPDATA%\io.synapse4.editor\logs\startup.log`；该目录不可写时回退到 `%TEMP%\io.synapse4.editor\logs\startup.log`。

## 手动修改配置

Profile 的 `payload` 是 Base64 编码的 JSON，`hash` 是按对象键递归排序后计算的 MD5。修改动态灵敏度控制点后，编辑器会同步重算 `customSensorAccelerations` 采样表，保存或导出时会重新计算 Profile MD5。

Razer Synapse 4 官方客户端的导入及设备参数生效由用户自行验证。

## 界面复刻与手动验收

界面参考位于 `fixtures/synapse4/driver_interface/`。产品、接收器与鼠标旋转插图从这些参考截图裁取，插图为静态示意。当前实现中，鼠标产品标签打开当前层映射列表，LED 与灯效沿用文件中的模式编号。部分游戏模式选项和鼠标硬件校准等缺少可确认导出字段的项目显示禁用控件或驱动操作说明。快速触发启用状态根据较新驱动导出与截图对应关系实现，关闭时移除对象，再次开启采用 0.4 mm 默认值，保存文件的驱动导入及生效待用户确认。键盘的 `calibratedKeys` 数据通过原始配置查看与编辑。

本轮按用户要求仅做编译验证，界面展示、实际操作、流畅度和驱动导入由用户手动确认。逐页检查项与已知差异见[驱动界面复刻与手动验收清单](docs/superpowers/plans/2026-12-04-gpui-hardware-ui.md#2026-12-08-驱动界面复刻手动验收)，流畅度和弹层检查见[性能调整手动验收](docs/superpowers/plans/2026-12-04-gpui-hardware-ui.md#2026-12-09-性能调整手动验收)，本轮默认键位、行程方向和布局检查见[触发行程与键位状态手动验收](docs/superpowers/plans/2026-12-04-gpui-hardware-ui.md#2026-12-09-触发行程与键位状态手动验收)，键位按键录入与应用名称检查见[键位录入与应用名称手动验收](docs/superpowers/plans/2026-12-04-gpui-hardware-ui.md#2026-12-09-键位录入与应用名称手动验收)。

## 当前实现目录

```text
synapse4-editor/
├── Cargo.toml
├── rust-toolchain.toml
├── crates/
│   └── synapse4-core/    # 配置协议、MD5 与曲线算法
├── src-gpui/             # GPUI 原生桌面应用
├── src-tauri/            # 共享文件服务、启动日志和 Windows 图标资源
└── fixtures/synapse4/   # 鼠标与键盘配置样本
```

`docs/plans/2026-12-01-tauri-synapse4-editor.md` 记录先前的 Tauri/React 开发过程，当前桌面程序入口为 `src-gpui`。
