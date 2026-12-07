# **Game1 阶段一代码安全与执行漏洞审计交接文档（复现用例与修复验收清单）**

# **1\. 审计基线与交接说明**

* 审计代码基线：[Game1 代码仓库](https://github.com/kim666kevin-pixel/Game1) 提交 `638d447`（v0.6.0，时代 1–5 落地态）。  
* 对齐策划与架构基准：[PC 端高隐蔽性挂机增量种田游戏架构设计方案](https://docs.google.com/document/d/1Krziao63l4zma7yefUXMGyFxtdy0CCx5BCSiRD4bRtU/edit)、[04\_时代 4 详设策划案](https://docs.google.com/document/d/1Qo3dV3EcxM9sSTXQOKoS8pHjBuBnQCFGRKWG1v1anfs/edit)、[05\_时代 5 详设策划案](https://docs.google.com/document/d/1C0XhHtwd1hPn2mtsFE43oQYkm1TVroN5qhST09uA_GI/edit) 及 [跨时代全量数值平衡表](https://docs.google.com/spreadsheets/d/1ltrpU0pTgnTV5J5Ax8iEOLq7U9fkqzZcN_etfvyDfog/edit)。  
* 阶段一目标：在启动时代 6（人类文明）研发与阶段二无作弊数值回归前，彻底清零全部 10 项已实证的 P0/P1/P2 代码执行漏洞与逻辑缺陷，并补齐专项自动化回归测试。

# **2\. 缺陷总览矩阵**

| 编号 | 级别 | 所属模块与精确源码定位 | 核心风险摘要 | 专项回归测试名 |
| :---- | :---- | :---- | :---- | :---- |
| AUD-01 | P0 | desktop-shell: `src-tauri/src/lib.rs:1040-1046`, `persistence.rs:85-99` | 退出进程异步存档竞态丢档；落盘失败静默吞错 | `quit_sync_flush_and_save_error_surfacing` |
| AUD-02 | P0 | game-core: `src/lib.rs:10538-10601`, `era2/kitchen.rs:68` | 时代 4 转生清空时代 2 图鉴且漏重置时代 5 与时代 1 设施 | `e4_reincarnation_strict_whitelist_and_full_reset` |
| AUD-03 | P0 | game-core: `era5/mod.rs:943-946`, `futures_warehouse.rs:279-325` | 时代 5 期货无限拆分刷线索、持仓无上限与止盈止损未校验 | `e5_futures_position_cap_clue_guard_and_tpsl_validation` |
| AUD-04 | P0 | game-core: `era4/scripting.rs:227-300` | 脚本码导入未对 slot\_idx 去重（绕过 12 槽上限）且未校验有限数 | `e4_script_import_dedup_and_finite_guard` |
| AUD-05 | P1 | game-core: `src/bignum.rs:87-118` | `format_short` 对 `(0,1)` 数值误显 `0.00T`；负超大数符号翻转 | `bignum_fractional_format_and_negative_clamp` |
| AUD-06 | P1 | sim-cli: `src/main.rs:479-483, 570-573` | 70 天模拟器强制置位绕过时代 3/4 通关校验 | `sim_cli_no_cheat_natural_clear_e1_to_e5` |
| AUD-07 | P1 | game-core: `era4/bank.rs:225-300` | 银行 3 倍杠杆贷款零违约惩罚且转生直接免债 | `e4_bank_loan_accrual_and_reincarnation_guard` |
| AUD-08 | P1 | game-core: `era5/futures_warehouse.rs:412-439` | 期货大步长推进先刷完所有行情再判止盈/爆仓，跳过中间拐点 | `e5_futures_per_epoch_liquidation_and_tpsl` |
| AUD-09 | P1 | desktop-shell: `src-tauri/src/win32_stealth.rs:85-126` | 高 DPI 屏 L1 出生在任务栏后方；L2 向下翻转无底边钳制 | `win32_dpi_workarea_and_l2_bottom_clamp` |
| AUD-10 | P2 | desktop-shell: `src-tauri/src/local_server.rs:106, 638, 650` | 本地 HTTP 服务单线程阻塞、POST Body 无上限、错误 JSON 未转义 | `local_server_body_limit_and_valid_error_json` |

# **3\. 逐项缺陷复现用例与修复验收规范**

## **AUD-01 \[P0\] 退出进程异步存档竞态丢档与落盘错误静默吞没**

* **源码定位**：`apps/desktop-shell/src-tauri/src/lib.rs:1040-1046`、`apps/desktop-shell/src-tauri/src/persistence.rs:85-99`  
* **最小复现步骤**：  
  * 启动桌面壳，执行一项高价值状态变更（如刚完成时代 5 期货平仓或时代 4 转生）。  
  * 在后台 60s 自动存档周期尚未触发前，立即点击托盘菜单「退出」。  
  * 观察到 `"quit_app"` 分支调用 `state.saver.enqueue(g.export_snapshot())` 后直接执行 `app.exit(0)`，后台 `mpsc` 写盘线程来不及执行 `save_atomic()` 即随进程终止，重启后最新操作回滚丢失。  
  * 另将 `saves/` 目录设为只读权限后运行游戏，`persistence.rs:91` 中 `let _ = store.save_atomic(&latest)` 静默吞掉 `Err`，L1/L3 界面无任何存档失败警告。  
* **修复规范**：  
  * 在 `EngineState` 或 `AsyncSaveHandle` 中暴露同步刷盘接口（如 `flush_sync(&SaveSnapshot) -> Result<(), String>` 或 `shutdown_and_join()`），`"quit_app"` 与窗口关闭退出路径必须同步完成 `save_atomic()` 后再调用 `app.exit(0)`。  
  * `AsyncSaveHandle` 维护最近一次存档状态（`last_save_ok: bool`、`last_save_error: Option<String>`、`last_saved_ts_ms: i64`），透出至 L3 系统设置与 L1/L2 警示玫瑰红提示，存档连续失败时明确提示用户检查目录权限或磁盘空间。  
* **验收标准**：构造 50 次快速"修改状态 \-\> 立即退出 \-\> 重载校验"循环，最新 `revision` 丢失率为 0%；只读目录测试能稳定在状态接口返回可读错误文案。

## **AUD-02 \[P0\] 时代 4【薪火传承】转生白名单漏存与跨时代重置漏洞**

* **源码定位**：`crates/game-core/src/lib.rs:10538-10601`、`crates/game-core/src/era2/kitchen.rs:68`  
* **最小复现步骤**：  
  * 在时代 2 解锁若干料理（写入 `era2.kitchen.discovered_dishes`）、酒窖品鉴与温室条目；进入时代 4 并解锁时代 5（持有时代 5 资产），随后在时代 4 执行 `GameCommand::ExecuteEra4Reincarnation`。  
  * 观察转生后结果：`self.era2 = Era2State::default()` 导致 `era2.kitchen.discovered_dishes` 等时代 2 已点亮图鉴全部归零（破坏永久保留白名单）；同时 `self.era5` 完全未重置，`self.tools`、`self.totem_grid`、`self.tea`、`self.irrigation_tier`、`self.reclaim_queue` 仍保留高阶状态。  
* **修复规范**：  
  * 严格对照《04\_时代 4 详设策划案》白名单，完整保留时代 1–4 所有已点亮/已提示图鉴集合（补全 `era2.kitchen.discovered_dishes` 及时代 2 各子模块图鉴发现状态，或将时代 2 已点亮条目收敛至 `era2.progression` 统一白名单字段）。  
  * 明确重置边界：时代 1 重置 `tools`、`totem_grid`、`tea`、`irrigation_tier`、`reclaim_queue`、`events_state`、`active_tasks`、`foraging`、`fishing` 局内运行态（仅保留基因库、精通池、图鉴发现、传家宝、编年史、伴侣世家谱系）；若已解锁时代 5，需明确业务策略——禁止在已进入时代 5 后反向调用时代 4 薪火传承，或在转生时同步重置时代 5 局内状态（保留时代 5 图鉴与传家宝）。  
* **验收标准**：单测构造满进度时代 1–5 存档并执行转生，断言白名单字段 100% 保持原值，且所有非白名单局内资产/设施/货币全部归回初始态。

## **AUD-03 \[P0\] 时代 5 期货无限刷线索、持仓无上限与止盈止损未校验**

* **源码定位**：`crates/game-core/src/era5/mod.rs:943-946`、`crates/game-core/src/era5/futures_warehouse.rs:279-325`  
* **最小复现步骤**：  
  * 激活时代 5「期货内幕锁盘」（0 手续费 \+ 显示 `next_direction_hint`）。  
  * 连续发送 100 次 `OpenEra5Futures`（每笔仅投入最低 50 金镑，方向与 `next_direction_hint` 一致）。  
  * 推进 120s 行情周期后逐笔调用 `CloseEra5Futures`，每笔均触发 `*self.clues.entry("clue_futures") += 1`，一轮即可白嫖 100 张期货线索直接开满图鉴。  
  * 另传入 `take_profit_pct: Some(0.0)` 或 `Some(f64::NAN)` 调用 `OpenEra5Futures`，接口返回成功并导致异常平仓行为。  
* **修复规范**：  
  * 对并发持仓数设置硬上限（如 `MAX_OPEN_FUTURES_POSITIONS: usize = 12`，或每合约最多同时持仓 2 笔）。  
  * 期货线索掉落改为需同时满足"单笔净盈利 \>= 保证金 \* 10% 且 净盈利 \>= 当前时代阶位阈值"并叠加冷却（如每 10 分钟最多产出 1 张 `clue_futures`）。  
  * `open_position` 严格校验 `take_profit_pct`（若 `Some(v)` 须 `v.is_finite() && (1.0..=1000.0).contains(&v)`）与 `stop_loss_pct`（须 `v.is_finite() && (1.0..=90.0).contains(&v)`）。  
* **验收标准**：单测验证超过持仓上限被拒、微仓高频平仓无法刷出多张线索、非法 TP/SL（0 / 负值 / NaN / Inf）全部返回 `Err`。

## **AUD-04 \[P0\] 时代 4 脚本码导入绕过 12 槽位上限与非有限阈值注入**

* **源码定位**：`crates/game-core/src/era4/scripting.rs:227-300`  
* **最小复现步骤**：  
  * 构造脚本码字符串 `G1E4S:` 后拼接 200 段 `slot_idx = 0` 的合法规则，并将 `cond_a_threshold` 设为 `NaN` 或 `inf`。  
  * 调用 `ImportEra4ScriptCode`，`import_text_code` 解析成功并将 200 条规则全部写入 `self.slots`，突破 `max_slots`（12/14）限制。  
* **修复规范**：  
  * 限制导入字符串最大长度（如 `<= 8192` 字节）与规则条数 `<= max_s`。  
  * 解析过程中使用 `HashSet<usize>` 检查 `slot_idx` 唯一性，发现重复槽位直接返回 `Err`。  
  * 对 `cond_a_threshold` 与 `cond_b_threshold` 强制校验 `is_finite()` 且限制在合理数值区间；`set_rule` 接口同步增加 `is_finite()` 校验。  
* **验收标准**：单测验证重复 `slot_idx`、超长文本码、超槽位数量及 `NaN`/`inf` 阈值导入均被拒绝，且原有有效脚本不被破坏。

## **AUD-05 \[P1\] `BigNumber::format_short` 小数误显 `0.00T` 与负超大数符号翻转**

* **源码定位**：`crates/game-core/src/bignum.rs:87-118`  
* **最小复现步骤**：  
  * 调用 `BigNumber::from_f64(0.5).format_short()`，返回值错误显示为 `"0.00T"`（因 `exponent = -1` 落入 `exponent < 15` 的 `_ => ("T", 12)` 分支）。  
  * 构造 `BigNumber { mantissa: -1.5, exponent: 320 }` 并调用 `to_f64_clamped()`，返回正的 `f64::MAX`。  
* **修复规范**：  
  * `format_short` 将 `self.exponent < 3` 统一走小数格式化（如 `self.exponent < 0` 时返回 `format!("{:.2}", self.to_f64_clamped())` 或对极小值返回 `"<0.01"`），确保 `match` 仅处理 `3..=14`。  
  * `to_f64_clamped` 在 `self.exponent > 308` 时根据 `self.mantissa.is_sign_negative()` 返回 `f64::MIN` 或 `f64::MAX`。  
* **验收标准**：单测覆盖 `0.0`、`0.001`、`0.5`、`999.9`、`1000.0`、`1e14`、`1e65` 及负数溢出边界，全部输出符合预期。

## **AUD-06 \[P1\] `sim-cli` 强行置位绕过时代 3 / 时代 4 通关门控**

* **源码定位**：`crates/sim-cli/src/main.rs:479-483`、`570-573`  
* **最小复现步骤**：阅读或运行 `sim-cli` 模拟 Day 1–70，当时代 3 或时代 4 未能按期达成毕业大考时，代码直接篡改快照强制设置 `town_charter_completed = true` 与 `founding_expo_completed = true`，掩盖真实数值卡点。  
* **修复规范**：移除强制置位作弊逻辑，改为若 Day 42 / Day 56 / Day 70 未自然通关则直接打印缺失的门控条件详情并以非零退出码报错（可在显式传入 `--allow-force-jump` 调试参数时才允许跳过，默认 CI 严格禁止）。  
* **验收标准**：无作弊参数运行 `sim-cli`，清晰输出时代 1–5 真实通关天数或精确暴露卡点指标，作为阶段二数值重校的客观基准。

## **AUD-07 \[P1\] 时代 4 银行杠杆贷款零违约惩罚与转生免债套利**

* **源码定位**：`crates/game-core/src/era4/bank.rs:225-300`  
* **最小复现步骤**：解锁杠杆贷款后调用 `TakeEra4BankLoan` 借入 3 倍时薪金币，随后永久不调用 `Era4BankRepayLoan`，或在转生前借满贷款消费后直接执行【薪火传承】，全程无任何利息滚动、违约扣款或转生限制。  
* **修复规范**：  
  * 在 `BankState::step()` 中为未结清贷款增加按小时复利计息（如每小时 `+0.5%`）或自动从时代 4 新增金币产出中按 25% 比例扣划还款，直至结清。  
  * 存在未结清贷款时，禁止执行【薪火传承】转生，或在转生结算时按未还余额比例扣减本轮结算的传承蓝图点预览值。  
* **验收标准**：单测验证贷款随时间产生还款扣划/利息变化，且带债转生被正确拦截或扣减结算收益。

## **AUD-08 \[P1\] 时代 5 期货大步长离线/加速跳过中间周期止盈止损与爆仓**

* **源码定位**：`crates/game-core/src/era5/futures_warehouse.rs:412-439`  
* **最小复现步骤**：开启高杠杆持仓并设置止盈 10% / 止损 15%，随后使用沙漏或传入 `dt_secs = 600.0`（5 个行情周期）调用 `advance()`。若第 2 周期价格已跌穿 \-90% 爆仓线但第 5 周期反弹回原价，当前代码会跳过爆仓判定。  
* **修复规范**：将止盈、止损、爆仓强平及量化网格判定移入 `while self.quote_timer_secs >= FUTURES_QUOTE_INTERVAL_SECS` 循环体内部，确保每推进 1 个行情周期（120s）立即执行一次逐周期撮合与风控结算（同时递减本周期对应的 `insider_lock_secs`）。  
* **验收标准**：单测对比"单次传入 `dt = 600s`"与"分 5 次传入 `dt = 120s`"的持仓盈亏、爆仓次数与结算金镑，两者结果完全一致（误差 `< 1e-6`）。

## **AUD-09 \[P1\] Windows 高 DPI 屏 L1 被任务栏遮挡及 L2 向下翻转底边裁切**

* **源码定位**：`apps/desktop-shell/src-tauri/src/win32_stealth.rs:85-126`  
* **最小复现步骤**：在 Windows 200% 缩放（4K 屏）下首次启动应用，`TASKBAR_BOTTOM_MARGIN_PX = 56` 按物理像素计算仅偏移 28 逻辑像素，L1 出生在系统任务栏后方；将 L1 拖至屏幕顶部下方约 400px 处单击展开 L2，向下翻转未做底边钳制导致底部按钮溢出可视区。  
* **修复规范**：  
  * 使用当前显示器的 `work_area()`（Tauri 2.0 `Monitor::work_area()` 或 Win32 `SystemParametersInfoW(SPI_GETWORKAREA)`）替代 `monitor.size() - 56`，自动避开任意位置与任意 DPI 缩放下的系统任务栏。  
  * `position_l2_near_l1` 中对 `y` 坐标增加 `[work_top + margin, work_bottom - l2_height - margin]` 双向边界钳制，确保 L2 在任何分辨率与缩放下完整可见。  
* **验收标准**：在 100% / 150% / 200% DPI 与任务栏置底/置右环境下实测，L1 默认位置完全露在任务栏上方，L2 任意停靠点展开均零裁切。

## **AUD-10 \[P2\] 本地 HTTP 服务单线程阻塞、POST Body 无上限与错误 JSON 未转义**

* **源码定位**：`apps/desktop-shell/src-tauri/src/local_server.rs:106, 638, 650`  
* **最小复现步骤**：  
  * 向 `/api/command` 发送包含非法引号的畸形 JSON，L650 `format!(r#"{{"error":"invalid_command","detail":"{}"}}"#, e)` 返回无法被前端 `JSON.parse()` 解析的损坏响应。  
  * 向 `/api/command` 或 `/api/sensor` 发送超大 Body（如 100MB），`read_to_string` 无大小限制，造成内存飙升并阻塞单线程主循环。  
* **修复规范**：  
  * 读取 POST Body 时使用 `std::io::Read::take(64 * 1024)` 限制单次请求体最大 64 KB，超限直接返回 HTTP 413。  
  * 所有错误响应统一通过 `serde_json::json!({ "error": ..., "detail": e.to_string() }).to_string()` 序列化，杜绝手拼 JSON。  
  * 仅在必要状态写入或独立后台 Tick 线程推进 `g.tick()`，高频只读 `/api/panel/*` 避免重复抢写锁；或为请求处理引入小规模线程池（如 2–4 worker）防止单个慢连接卡死本地控制台。  
* **验收标准**：单测发送畸形 JSON 返回合法可解析的 400 JSON；发送 \>64KB Body 返回 413 且内存平稳。

# **4\. 阶段一验收退出门禁（Exit Criteria）**

* **P0 零遗留**：AUD-01 至 AUD-04 全部修复合入，4 项专项回归单测全部通过。  
* **P1/P2 闭环**：AUD-05 至 AUD-10 全部修复合入，`cargo test --workspace` 全量通过且 0 编译器警告。  
* **存档完整性门禁**：新增"v0.1–v0.6 历史存档加载 \+ 退出同步落盘 \+ 只读目录报错提示"自动化验证全部绿灯。  
* **进入阶段二前置条件**：`sim-cli` 移除默认作弊跳过逻辑并能输出真实的 Day 1–70 通关/卡点诊断报告，为阶段二数值重校提供可信基线。

