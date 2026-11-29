# Game1 — 从一亩农田到人类文明

PC 端高隐蔽性挂机增量种田游戏项目（Headless + Local-First + 多前端架构，支持 Tauri 轻量桌面常驻浮条与本地 Web 控制台）。

## 目录结构

```text
Game1/
├── docs/                                   # 项目资料（与 Google Drive 双向同步）
│   ├── .gdrive-sync.json                   # Google Drive 文件与目录 ID 映射清单
│   ├── 01_技术架构/                         # 技术架构设计方案
│   ├── 02_游戏策划/                         # 总纲及时代 1–3 详设策划案
│   ├── v0.1_垂直切片研发方案与排期计划.md   # v0.1 垂直切片（18 人天）边界、排期与数值约束
│   ├── v0.1 版本研发计划清单（架构基座 + 时代 1–3）.xlsx
│   └── 从一亩农田到人类文明：PC 摸鱼挂机增量游戏亮点展示.pptx
├── .gitignore
└── README.md
```

## 协同与同步规范

- **文档同步（Google Drive）**：所有设计文档、策划案、计划表与演示文稿维护在 `docs/` 下，对应 Google Drive 文件夹 [`Game1_项目资料`](https://drive.google.com/drive/folders/1phMfQdqWQ8jnpSYAaHoU9cjqAcFuo9Ov)。各文件对应的 Drive `fileId` 与目录映射记录在 [`docs/.gdrive-sync.json`](docs/.gdrive-sync.json) 中，更新后通过 `gdrive` 同步回云端。
- **代码同步（GitHub）**：本项目代码与文档版本均通过 Git 维护，并同步至私有 GitHub 仓库 `Game1`（默认主分支 `main`）。
