# Razer Synapse 4 配置编辑器

基于 **Tauri v2 + Rust** 规划的本地离线 `.synapse4` 配置文件可视化解析与编辑器（支持全产品线配置通用解析、动态灵敏度曲线 `0.01` 精确编辑与 250 点硬件 LUT 重算、规范化 MD5 自动重签名）。

## 当前仓库目录

```text
razer-editor/
├── docs/
│   ├── plans/
│   │   └── 2026-12-01-tauri-synapse4-editor.md   # Tauri v2 + Rust 详细开发计划
│   └── prototypes/
│       ├── v1-three-pane/                        # 交互原型 v1 归档（三栏布局）
│       └── v2-canvas-tree/                       # 交互原型 v2 定稿（无限画布折线树 + 顶部悬浮弹层 + 折页 JSON）
├── fixtures/
│   └── synapse4/
│       ├── mouse/                                # 鼠标实测 .synapse4 样本与曲线截图
│       └── keyboard/                             # 磁轴键盘实测 .synapse4 样本
└── .gitignore
```

## 快速预览原型

直接在浏览器中打开最新定稿交互原型（纯离线单文件，已内置样本数据）：

- `docs/prototypes/v2-canvas-tree/index.html`

## 开发计划

完整技术架构、目录规划与分阶段 TDD 实施任务见：

- `docs/plans/2026-12-01-tauri-synapse4-editor.md`
