# **Game1 v0.2.1 发布说明与验收报告（时代 1 完整对齐版）**

## **1. 版本定位**

`v0.2.1`（研发代号 **V0.21-M1~M5**）对照《PC 端高隐蔽性挂机增量种田游戏架构设计方案（v1.3 修订版）》与《01_时代 1 详设策划案：荒野农耕（Day 1–Day 14）》，完成了核心并发/能力锁原语重构、16 块地与动态市场经济对齐、5 阶农具与三伴侣对齐、三态线索图鉴与 3 槽纯陪伴盆景，以及 L3 控制台 8 页签收敛与 `0.2.1` 便携版发布。

---

## **2. 核心交付清单（V0.21-M1 至 V0.21-M5）**

1. **V0.21-M1 核心原语基座（`WorkforcePool` + `CapabilityGate` + 专注双轨）**：
   - 新增 `crates/game-core/src/workforce.rs` 与 `configs/e1_population_housing.json`：实现 `WorkforcePool`（总容量 1 → 12 人、房屋扩建阶梯、单人单岗互斥不变量、合力公式 `1 + 0.6 * (n - 1)`、任务中断保留进度、`workforce_cost: 0` 豁免）与【干劲十足 +25%】补给开关。
   - 新增 `crates/game-core/src/capability.rs`：建立非消耗性能力锁 `CapabilityGate`（工具材质阶/科技/图鉴数/节气与天时条件）。
   - 升级专注双轨系统：拆分为 `focus_gauge`（5 分钟衰减缓冲 + 三档被动光环 `1.0x / 1.5x / 2.5x`）与 `workflow_energy`（≥80% 每分钟凝结 2 点农忙精力，初始上限 100），对接一键过载爆发、磨刀石全套附魔（15 点）、免费洗练（10 点）与育种催化（30 点）。
   - L1 浮条空闲人口提示与 L3 顶部固定状态栏（含人口分布悬浮卡与扩建入口）。

2. **V0.21-M2 16 块农田开垦队列 + 四阶灌溉 + 动态物价 + 种子链路**：
   - `crates/game-core/src/farming.rs`：`MAX_PLOTS` 扩至 16 块，新增开垦队列（10s–8h、锄头能力锁、派驻人口合力加速）与土地品阶改造耗时/能力锁；实装四阶灌溉（手动提水 / 水井挑水 / 自流沟渠 / 木制水车）与细化湿度曲线。
   - `crates/game-core/src/inventory.rs`：实装单品市场饱和度阶梯降价（`100% → 85% → 70% → 50% → 30%`）与节气/换季/多品类回暖机制，自动出售自动跳过 `<50%` 滞销品；实装种子库存与五条获取链路。
   - 农田、开垦、钓点、采集区、锻造与育种模块内置就地 `[-] 当前人数 [+] [满编]` 分配控件。

3. **V0.21-M3 5 阶农具锻造 + 双杯晒茶 + 昆虫 4 槽光环 + 信鸽黑羽**：
   - `crates/game-core/src/tools.rs`：扩展为 `木 → 石 → 铜 → 铁 → 精钢` 5 阶，补齐「药锄」定位，加入 2–15 分钟人口锻造队列、锁定词条洗练、10 点农忙精力免费洗练与 15 点农忙精力全套 1h 锋利度 +25% 附魔。
   - `crates/game-core/src/tea.rs`：支持 2 杯茶饮并行生效、5–15 分钟晒架晾晒队列及自动续杯。
   - `crates/game-core/src/ecology.rs`：增加诱虫灯建造与 4 个田间益虫光环槽主动装配。
   - `crates/game-core/src/companions.rs`：第三伴侣切换为信鸽「黑羽」（支持提前 1 轮精准天气预报），补齐大黄线索掉落与花花防鼠害/自动捕虫；旧存档 `crane` 自动平滑迁移至 `pigeon_heiyu`。

4. **V0.21-M4 三态线索图鉴 + 3 槽纯陪伴盆景 + 双树嫁接**：
   - `crates/game-core/src/compendium.rs`：升级为 `Fog (???) → Hinted (提示条件) → Discovered (已点亮)` 三态线索图鉴与 5 类可掉落线索道具（100% 优先揭示未知条目，全揭示后自动折算 `+250` 铜钱与专精经验）。
   - `crates/game-core/src/bonsai.rs`：改为 3 槽位（迎客青松 / 岁寒古梅 / 翠影湘竹）纯粹陪伴成长，取消铜钱速成（`nurture_cost = 0`），仅由真实挂机时长与专注能量推进。
   - `crates/game-core/src/genetics.rs`：实装多年生双树嫁接（`GraftTrees`，消耗 5,000 铜钱，上限 4 株，每株 +12% 基因软上限倍率）。

5. **V0.21-M5 L3 八页签收敛、回归测试与 `0.2.1` 发布**：
   - `apps/web-console/src/App.tsx`：将 L3 控制台收敛为设计文档指定的 **8 大独立功能页签**（01 农田与节气 / 02 溪畔垂钓 / 03 荒野采集与伴侣 / 04 背包集市与物价 / 05 工具晒茶与生态 / 06 任务旅人与竞猜 / 07 育种嫁接与盆景 / 08 科技与线索图鉴），全板块保持 `?` 悬停规则说明。
   - 清理 `local_server.rs` 与 `lib.rs` 全部编译告警；新增 `v02_snapshot_migrates_cleanly_to_v021` 存档迁移回归测试。
   - Workspace 版本升级至 `0.2.1`，重新构建便携版 `desktop-shell.exe`。

---

## **3. 验收指标（2026-11-30 实测）**

* **零全局键盘钩子红线**：`apps/` 与 `crates/` 内 `WH_KEYBOARD_LL` 检索数为 `0`。
* **前端构建（`0.2.1`）**：`npm.cmd --prefix apps/web-console run build` 0 错误通过（34 modules，`334ms`）。
* **自动化测试**：`cargo test --workspace` 零告警、全量通过（`game-core` 57/57 + `desktop-shell` 3/3，共计 60/60，含 `v01_minimal_snapshot_migrates_cleanly_to_v02` 与 `v02_snapshot_migrates_cleanly_to_v021`）。
* **14 天数值模拟器**：`cargo run -p sim-cli` Day 01 `rate=483.6/s | coins=79.59k` 平稳演进至 Day 14 `rate=126.37k/s | coins=12.02M | techs=44/80 | comp=120/264 | mastery=Lv.19`。
* **便携版可执行文件**：`target/release/desktop-shell.exe` 编译通过（`12,064,256` 字节）。
