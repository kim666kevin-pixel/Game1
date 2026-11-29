# **Game1 v0.1 垂直切片发布说明与验收报告**

## **1. 版本概述**
`v0.1` 垂直切片（`V01–V18`）已全部完成并验证通过，交付了可本地独立运行的 PC 高隐蔽性挂机增量种田游戏闭环与 Headless 数值模拟器。

## **2. 核心交付清单**
- **M0 PC 隐蔽交互外壳（`V01–V05`）**：
  - Tauri 2.0 + Rust Workspace 三包结构（`game-core` / `sim-cli` / `desktop-shell` + `web-console`）；
  - L1 浮条：`WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` 无焦点置顶、`SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` 防截屏/投屏、3 套伪装皮肤（`ime` / `monitor` / `ide`）及边缘吸附；
  - 全局老板键 `Ctrl+Shift+H` 秒级显隐 + 系统托盘常驻（`IME Service Host`）；
  - L2 单击纯文本快捷抽屉（6 按钮 + 5 行事件流，失焦/`Esc` 自动收起）；
  - L3 本地动态端口服务（`127.0.0.1:0` + `session_token` + `Origin` 校验）与 BI 表格控制台（`01 农田与节气` / `02 溪畔垂钓` / `03 任务与科技精通`）。
- **M1 确定性核心引擎与安全存储（`V06–V11`）**：
  - `BigNumber` 大数运算与分段幂次软上限 `softcap()`、`StatCache + dirty_tags` 缓存、持久化 `ChaCha8Rng`；
  - `GetLastInputInfo` 零钩子活跃度采集（默认无 `WH_KEYBOARD_LL` 钩子，支持纯时间/番茄钟切换）；
  - 两层离线补算（解析公式层 + 60s 宏观步进，含时间回拨钳制保护）与离线时间沙漏；
  - 双缓冲 `gzip + CRC32` 原子快照（后台异步 IO、3 份滚动备份、Base64 `G1S1:` 导入导出）。
- **M2 时代 1 核心玩法闭环（`V12–V15`）**：
  - 12 种代表作物/果树、9 块地开垦、24 节气 240s 轮转、土壤肥力/湿度与豆科固氮轮作；
  - 3 大钓点 18 种鱼类奇物自动垂钓与漂流瓶拆封；
  - 20 套滚动迷你任务、24 项四分支核心科技、Lv.1–99 单品 Mastery 与 25% 通用精通池溢出。

## **3. 数值校准与 QA 验收结果（`V16–V18`）**
| 验收项目 | 实测结果 | 状态 |
| :--- | :--- | :--- |
| **安全审计** | 全工程源码零 `WH_KEYBOARD_LL` 键盘钩子调用 | 通过 |
| **自动化单元测试** | `cargo test --workspace` 共 23 项全过（`game-core` 20/20 + `desktop-shell` 3/3） | 通过 |
| **100 次强写与坏档恢复** | `stress_100_atomic_saves_zero_corruption` 损坏主档后无损恢复 `rev 99` | 通过 |
| **48h 离线结算性能** | `offline_48h_performance_under_250ms` Debug 构建下实测耗时远低于阈值 | 通过 |
| **14 天数值校准曲线** | Day 01 `93.0/s`（`13/24` 科技, `Lv.5`）→ Day 14 `5.60k/s`（`22/24` 科技, `Lv.22`） | 通过 |
| **Release 便携产物** | `target/release/desktop-shell.exe`（`10,717,696` bytes ≈ `10.22 MB`） | 通过 |

## **4. 本地运行与构建指南**
- **启动便携版**：构建前端 `npm.cmd --prefix apps/web-console run build` 后直接运行 `target/release/desktop-shell.exe`（或 `cargo run -p desktop-shell`）；
- **运行 14 天模拟器**：`cargo run --release -p sim-cli -- --csv sim14d.csv`。
