# synapse4-editor

基于 **Rust + GPUI** 的 Windows 原生桌面编辑器，用于离线查看、编辑和导出 Razer Synapse 4 `.synapse4` 配置文件。桌面界面由 GPUI 直接绘制，不依赖 WebView2 或浏览器运行时。

## 功能

- 打开 `.synapse4` 和 `.json` 配置，按 Profile、设备配置分类与字段编辑，保留未知字段。
- 切换动态灵敏度预设和自定义模式，在曲线图中拖动、添加和删除自定义控制点。悬浮控制点可查看坐标，曲线图随窗口自适应，滚轮可滚动较长的编辑内容。
- 根据曲线控制点重算 250 点硬件采样表与 Profile MD5。提供签名状态、采样表、撤销/重做和一键规整到 `0.01`。
- 支持打开、拖放、保存和导出配置。覆盖保存时创建 `.bak` 备份，窗口关闭时保护未保存修改。
- 提供配置字段查找及常用桌面快捷键。

当前 GPUI 界面将较长的数组显示为摘要，尚未提供旧界面的原始 JSON 编辑、曲线模板套用和原曲线对比入口。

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
