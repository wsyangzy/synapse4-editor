# synapse4-editor

[![Windows 构建状态](https://github.com/wsyangzy/synapse4-editor/actions/workflows/windows.yml/badge.svg?branch=main)](https://github.com/wsyangzy/synapse4-editor/actions/workflows/windows.yml)

![synapse4-editor 应用图标](docs/screenshots/app-icon.png)

**在 Windows 上离线查看、编辑和导出 Razer Synapse 4 配置。**

synapse4-editor 使用 **Rust 和 GPUI** 构建原生桌面界面。打开驱动导出的 `.synapse4` 配置，即可切换配置组，调整鼠标或键盘参数，再将结果保存到原文件或导出为副本。

## 界面预览

以下截图来自 Windows 上运行的 GPUI 编辑器，使用仓库自带的鼠标和键盘配置样本。

### 鼠标性能

![Razer Viper V3 Pro 性能页，显示鼠标轮询率和 DPI 调整控件](docs/screenshots/mouse-performance.png)

### 键盘触发

![Razer Huntsman V3 HE 磁轴键盘的触发页，选中 W 键后显示逐键触发行程](docs/screenshots/keyboard-trigger.png)

### 动态灵敏度曲线

![Razer Viper V3 Pro 高级页，显示自定义动态灵敏度曲线与控制点](docs/screenshots/dynamic-sensitivity.png)

### 启动页

![synapse4-editor 启动页，提供选择配置文件和拖放入口](docs/screenshots/start.png)

## 功能

- **鼠标参数**。调整 DPI、独立 X/Y 灵敏度、DPI 档位、轮询率、动态灵敏度曲线以及鼠标旋转。设备面板也提供按键映射、电源和校准相关配置。
- **键盘参数**。通过键盘图例选择一枚或多枚按键，调整触发行程和快速触发，切换标准与 Hypershift 层。SNAP TAP 和双键敲击优先支持直接按键录入。
- **配置组与原始字段**。在顶栏切换 Profile，使用「原始配置」查看和编辑字段。支持中英文查找、撤销和重做。
- **数据校验**。在工具栏查看 Profile MD5 校验结果和 250 点硬件采样表。调整动态灵敏度曲线时会重算采样表，保存或导出时会重新计算 Profile MD5。

## 打开与保存

1. 点击「打开配置文件」或按 `Ctrl+O`。也可把 `.synapse4` 文件拖进窗口，或打开采用相同封装格式的 `.json` 文件。
2. 在设备分页中修改参数。用 `Ctrl+K` 搜索配置项，或通过顶栏的「原始配置」编辑字段。
3. 按 `Ctrl+S` 保存到原文件，覆盖时自动创建 `.bak` 备份。按 `Ctrl+Shift+S` 选择路径，导出 `.synapse4` 副本。
4. 打开配置时，点击右上角 × 会关闭当前配置并返回启动页。有未保存的改动时，可以保存、放弃或取消关闭。在启动页点击 × 会退出程序。

## 运行与构建

如需直接运行，下载 `synapse4-editor-windows-x64.zip`，解压后双击 `synapse4-editor.exe`。同页提供 `SHA256SUMS.txt`，可用 PowerShell 的 `Get-FileHash -Algorithm SHA256` 核对下载包。 [GitHub Releases](https://github.com/wsyangzy/synapse4-editor/releases)

从源码构建需要 Windows MSVC 工具链和 Windows SDK。仓库用 `rust-toolchain.toml` 固定 Rust 工具链。在仓库根目录运行以下命令。 [工具链配置](rust-toolchain.toml)

```powershell
cargo run --locked -p synapse4-editor
cargo run --locked -p synapse4-editor -- "fixtures/synapse4/mouse/v3p_1600×0.175.synapse4"
```

使用以下命令生成 Windows 可执行文件。

```powershell
cargo build --release --locked -p synapse4-editor
```

构建产物位于 `target/release/synapse4-editor.exe`，可直接双击运行。程序使用原生桌面界面，运行环境为 Windows x64。

启动日志默认写入 `%LOCALAPPDATA%\io.synapse4.editor\logs\startup.log`，该目录不可写时使用 `%TEMP%\io.synapse4.editor\logs\startup.log`。

## 配置样本

仓库提供 Razer Viper V3 Pro 鼠标和 Razer Huntsman V3 HE Magnetic 8KHz 键盘的配置样本。 [鼠标样本](fixtures/synapse4/mouse/) · [键盘样本](fixtures/synapse4/keyboard/)

## 开发与验证

- 桌面入口、窗口交互和设备面板位于 `src-gpui/`。 [桌面应用源码](src-gpui/)
- 配置编解码、Profile MD5 和曲线采样算法位于 `crates/synapse4-core/`。 [核心库源码](crates/synapse4-core/)
- Windows 可执行文件内嵌项目应用图标，README 使用同一图标的 PNG 预览。 [PNG 图标](docs/screenshots/app-icon.png) · [ICO 图标](src-tauri/icons/icon.ico) · [SVG 矢量源文件](src-tauri/icons/app.svg)

使用以下命令运行核心库及应用测试。

```powershell
cargo test --workspace --locked
```

推送到 `main`、向 `main` 提交 Pull Request 或手动运行工作流时，GitHub Actions 会检查格式、运行测试并生成 Windows x64 构建产物。推送 `vX.Y.Z` 版本标签后，同一工作流会在构建成功时将 ZIP 和校验文件发布到对应的 GitHub Release。 [Windows Build and Release](https://github.com/wsyangzy/synapse4-editor/actions/workflows/windows.yml)

部分硬件校准和游戏模式选项受导出字段覆盖范围限制，界面提供操作说明或禁用控件。SNAP FLEX 的非空键位结构仍待驱动导出样本确认。完整的窗口交互、保存与导出流程，以及导出的配置在 Razer Synapse 4 中的导入和设备生效，需要在 Windows 与对应设备上手动验证。 [手动验收清单](docs/superpowers/plans/2026-12-04-gpui-hardware-ui.md#2026-12-08-驱动界面复刻手动验收)
