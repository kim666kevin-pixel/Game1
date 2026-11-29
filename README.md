# Game1 — 从一亩农田到人类文明

PC 端高隐蔽性挂机增量种田游戏项目（Headless 确定性核心 + Local-First + 多前端架构，v1.2 架构修订版）。

## 目录结构

```text
Game1/
├── apps/
│   ├── desktop-shell/src-tauri/            # Tauri 2.0 桌面壳（单实例锁 / L1/L2 / 老板键）
│   └── web-console/                        # React + TypeScript L1/L2/L3 前端界面
├── crates/
│   ├── game-core/                          # Rust 确定性核心引擎（大数/StatCache/PRNG/快照）
│   └── sim-cli/                            # Headless 14 天数值模拟器 CLI
├── configs/
│   └── core_schema.json                    # 核心 Schema 与初始资源配置
├── docs/                                   # 项目资料（与 Google Drive 双向同步）
│   ├── .gdrive-sync.json                   # Google Drive 文件与目录 ID 映射清单
│   ├── 01_技术架构/                         # 技术架构设计方案（v1.2）
│   ├── 02_游戏策划/                         # 总纲及时代 1–3 详设策划案
│   ├── v0.1_垂直切片研发方案与排期计划.md   # v0.1 垂直切片（18 人天）边界、排期与数值约束
│   ├── v0.1 版本研发计划清单（架构基座 + 时代 1–3）.xlsx
│   └── 从一亩农田到人类文明：PC 摸鱼挂机增量游戏亮点展示.pptx
├── Cargo.toml                              # Rust Workspace 配置
├── package.json                            # Monorepo 快捷脚本
├── .gitignore
└── README.md
```

## 本地构建与校验

- **前端检查与构建**：`npm.cmd --prefix apps/web-console run build`
- **Rust 核心检查与测试**（需本机安装 Rust 工具链与 MSVC Build Tools）：
  - `cargo check --workspace`
  - `cargo test -p game-core`
  - `cargo run -p sim-cli`

## 协同与同步规范

- **文档同步（Google Drive）**：所有设计文档、策划案、计划表与演示文稿维护在 `docs/` 下，对应 Google Drive 文件夹 [`Game1_项目资料`](https://drive.google.com/drive/folders/1phMfQdqWQ8jnpSYAaHoU9cjqAcFuo9Ov)。各文件对应的 Drive `fileId` 与目录映射记录在 [`docs/.gdrive-sync.json`](docs/.gdrive-sync.json) 中，更新后通过 `gdrive` 同步回云端。
- **代码同步（GitHub）**：本项目代码与文档版本均通过 Git 维护，并同步至私有 GitHub 仓库 `Game1`（默认主分支 `main`）。
