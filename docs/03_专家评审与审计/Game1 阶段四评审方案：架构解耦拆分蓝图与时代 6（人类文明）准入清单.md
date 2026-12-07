# **Game1 阶段四评审方案：架构解耦拆分蓝图与时代 6（人类文明）准入清单**

# **1\. 阶段定位与前置依赖**

* **归档基准**：基于 [Game1 代码仓库](https://github.com/kim666kevin-pixel/Game1)（提交 `638d447`）与 [06\_时代 6 详设策划案：人类文明（Day 71–Day 84+）](https://docs.google.com/document/d/1LHvXYjCZXi8Fpi6lhGFThuY-dVRwWqq4bu6BSwZCiBE/edit)。  
* **前置门禁**：须在 [阶段一代码安全与执行漏洞审计交接文档](https://docs.google.com/document/d/1LNae8oGfArRMFu-PqL09LUa552kdmaANq0DEnT6MbMI/edit)、[阶段二专项方案](https://docs.google.com/document/d/1uL74w4Q8HF0dWS88PlrLs_40KCoYodLy5xZYefKCaw4/edit) 与 [阶段三实机验收表](https://docs.google.com/document/d/1_6WIrcmDKtz5Nz-k-p6zGTc6PXbCqLXzsUXMKcPIlLo/edit) 全部签核通过后执行。  
* **核心目标**：消除现网核心层与前端层的"上帝文件"维护债务，打通时代 4–5 跨时代脚本联动，冻结跨版本存档迁移基线，为时代 6（核聚变电网、36 槽嵌套脚本、二层转生【文明纪元重演】、6 大星级挑战、2–4 条并行子时间线及 `1e65+/s` 数值量级）提供可长期演进的工程底座。

# **2\. 现网架构债务体检与精准拆分蓝图**

## **2.1 Rust 核心引擎（`crates/game-core/src/lib.rs`，现网 15,638 行）**

现网 `lib.rs` 承载了 `tick()`（L543–2532，约 1,990 行）、巨型单函数 `apply_command()`（L2533–10365，约 7,830 行）、面板 DTO 组装与转生（L10366–12184，约 1,820 行）以及全部集成单测（L12185–15638，约 3,450 行）。若直接叠加时代 6 的 11 大板块与多时间线，单文件将突破 20,000 行，极易再次发生"转生漏重置跨时代字段"类回归事故。

| 目标拆分模块 | 迁出职责范围 | 预期单文件规模 | 架构收益 |
| :---- | :---- | :---- | :---- |
| `engine/tick.rs` | `tick()`、两层离线补算、专注槽两段式衰减与跨时代反哺总线 | `< 800 行` | 离线/在线演算完全独立，便于做 48h 误差与耗时基准测试 |
| `engine/dispatch_e1.rs` \~ `dispatch_e5.rs` | 按时代拆分 `apply_command` 路由分发（保留 `lib.rs` 仅做顶层枚举转发） | 每文件 `600–1,200 行` | 新增时代 6 只需挂接 `dispatch_e6.rs`，零侵入修改旧时代 |
| `engine/prestige_bus.rs` | 统一收敛时代 4【薪火传承】与时代 6【文明纪元重演】两层转生白名单与全时代重置契约 | `< 500 行` | 用编译期结构体解构校验确保任何新增时代字段永不漏重置 |
| `engine/panels/` | 各时代 Panel DTO 只读聚合与统一 `HudSummary` / `DrawerQuick` 装配 | 每文件 `< 600 行` | 读写逻辑彻底分离，方便引入缓存降低高频轮询锁竞争 |
| `crates/game-core/tests/` | 将 `lib.rs:12185-15638` 的集成测试拆分为 `era1_tests.rs` \~ `era5_tests.rs` 与 `migration_tests.rs` | 每文件 `< 700 行` | 支持按时代并行编译与定向快速回归 |

## **2.2 前端与通信适配层（`apps/web-console/src/` & `apps/desktop-shell/`）**

| 现网痛点文件 | 现网规模 | 拆分与收口方案 | 预期收益 |
| :---- | :---- | :---- | :---- |
| `apps/web-console/src/tauriBridge.ts` | 3,214 行 | 按时代拆分为 `bridge/core.ts`、`bridge/era1.ts` \~ `bridge/era5.ts` 与统一 `bridge/types.ts` | 新增时代 6 接口清晰隔离，消除 3,000 行单文件类型合并冲突 |
| `apps/web-console/src/App.tsx` | 3,287 行 | 抽离 `L1BarView.tsx`、`L2DrawerView.tsx`、`Era1Console.tsx` 与 `usePollingEngine.ts`，使 `App.tsx` 退回纯壳层路由（`< 400 行`） | 时代 1–6 控制台完全同构，消除时代 1 逻辑硬编码在顶层的问题 |
| `Era2Console.tsx` \~ `Era5Console.tsx` | 各 1,067–1,825 行 | 抽取通用 `WarehouseMarketSection.tsx`、`TechCompendiumSection.tsx`、`CharterGateCard.tsx` 三大跨时代复用组件 | 削减 40%+ 重复 UI 代码，确保总仓、图鉴与毕业大考交互 100% 统一 |
| `apps/desktop-shell/src-tauri/src/local_server.rs` | 726 行 | 引入路由表宏/分组函数并补齐 64KB Body 上限、合法 JSON 序列化与只读锁优化（AUD-10 收口） | 避免每增一时代复制粘贴 15 段重复路由代码 |

# **3\. 时代 4–5 跨时代联动补齐（历史欠账清零）**

* **IF-THEN 极客脚本接入时代 5 期货原语**：在 `crates/game-core/src/era4/scripting.rs` 的 `ScriptEvalContext` 中新增时代 5 期货关键指标（指定合约现价百分位、内幕方向提示、在途持仓未实现盈亏率、保证金占比）及动作原语（按脚本开多/开空/止盈平仓），将现网孤立的 `QuantGridRule` 升级为脚本引擎的高级预设模板，并为时代 6 的 **36 槽嵌套脚本** 奠定统一的 AST/条件树基础。  
* **跨时代反哺总览面板**：在 L3 顶栏或各时代总览页签顶部提供轻量只读"跨时代反哺链路"卡片（集中展示时代 2 厩肥 `+30%`、时代 4 蒸汽化肥 `×10`、时代 5 石化复合肥 `×20`、博物院软实力与传家宝共鸣状态），降低后期玩家切回旧时代核对的认知负担。

# **4\. 时代 6（人类文明）研发准入评审清单（6 大硬性技术前瞻）**

在新建 `crates/game-core/src/era6/` 与 `configs/e6_*.json` 前，必须逐项确认以下 6 项底层能力就绪：

* **全链路 `BigNumber` 数值边界核验（应对 `1e40` → `1e65+ /s`）**  
  * 审查所有时代 6 货币（全球信用点）、算力（FLOPS）与奇观造价链路，严禁在核心加减乘除中隐式降级为 `u64` 或未受保护的 `f64` 累加。  
  * 统一使用 `BigNumber` 原生运算，并在 `bignum.rs` 补齐 `sub_clamped`、`div`、`powf` 等基础算子与单元测试。  
* **二层转生【文明纪元重演】与 6 大星级限制挑战架构**  
  * 在 `engine/prestige_bus.rs` 中建立两层重置策略枚举（`PrestigeTier::Tier1Legacy` 与 `PrestigeTier::Tier2Civilization`），严格编码二层转生的保留白名单（8 座奇观蓝图、挑战勋章、图鉴总等级、百草基因库、百兽血统谱、历史名士资格、60 节点文明基因树、全部 24 席传家宝与编年史）。  
  * 设计全局 `ActiveChallengeModifiers`（对应《永冬荒年》《无商孤岛》《极简工坊》《苛政考验》《静默修道》《大一统 24h 速通》6 项可叠加星级规则），以统一修饰器注入各时代计算管线，严禁在业务代码中散落硬编码判断。  
* **2–4 条并行子时间线（Parallel Timelines）的性能与存档预算**  
  * 子时间线严禁完整克隆整棵 `GameEngine` 结构体，避免存档体积倍增与 48h 离线补算超时。  
  * 采用轻量化 `SubTimelineSnapshot`（仅保留流派选择、算力分配、精简宏观产率状态与精华回流系数），单条子时间线存档增量控制在 `< 8 KB`，确保 4 条并行时 48h 离线补算总耗时维持在 `< 250ms`。  
* **36 槽嵌套脚本与 0.5 秒高频轮询的离线等价性**  
  * 嵌套子程序强制限制最大递归深度（`MAX_NESTING_DEPTH = 3`）与单 Tick 最大动作执行次数，杜绝死循环。  
  * 在 60s 宏观离线步长中对 0.5s 脚本采用批量等效结算或冷却聚合，杜绝离线卡顿。  
* **跨时代传家宝 6 组情感共鸣与时代 6 文明火种塔接口**  
  * 在 `crates/game-core/src/heirloom.rs` 落地 6 组跨时代情感共鸣（每组 `+5%`，独立温情软上限乘区封顶 `+30%`），确保不击穿 84 天数值平衡表。  
  * 预留【文明火种塔 12 阶封顶】与第二阶段多元宇宙跃迁的只读只写契约接口。  
* **存档 Schema 版本迁移基线冻结（`snapshot.rs`）**  
  * 固化 `v0.1`、`v0.2`、`v0.3`、`v0.4`、`v0.5`、`v0.6` 共 6 份真实历史快照 fixture 至 `crates/game-core/tests/fixtures/`。  
  * 规定任何新增时代 6 字段必须标注 `#[serde(default)]`，且必须通过全量历史快照的无损反序列化测试。

# **5\. 阶段四验收退出门禁（Exit Criteria）**

* **结构减债达标**：`crates/game-core/src/lib.rs` 瘦身至 `< 1,500 行`，`apps/web-console/src/App.tsx` 瘦身至 `< 500 行`，无任何功能退化。  
* **跨时代脚本闭环**：时代 4 IF-THEN 脚本可稳定驱动时代 5 期货条件与动作，专项集成测试全量通过。  
* **历史存档 100% 兼容**：v0.1–v0.6 全量历史快照迁移回归测试全绿，且 `BigNumber` 完整支撑 `1e65+` 运算无精度崩坏。  
* **时代 6 正式立项放行**：上述门禁全部签核完成即触发归档，正式按《06\_时代 6 详设策划案》启动 v0.7.0（时代 6：人类文明）开发迭代。

