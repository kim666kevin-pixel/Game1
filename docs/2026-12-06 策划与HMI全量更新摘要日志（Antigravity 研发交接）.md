# **2026-12-06 策划与 HMI 全量更新摘要日志（Antigravity 研发交接）**

# **1\. 今日新增与更新文档全清单（可直接同步至本地仓库 `docs/`）**

| 文档名称 | 存放目录 | 变更类型 | 核心内容摘要 |
| :---- | :---- | :---- | :---- |
| [PC 端 L1-L2-L3 统一 HMI 设计规范](https://docs.google.com/document/d/1n58EjUuZn65Qo-RBAN6fd6vXuFe5yHZ22Ty0joN0v64/edit) | `01_技术架构` | 新建并定稿 | 统一 L1/L2/L3 像素与交互规范、4 色语义与日间宣纸/护眼暗灰双主题、线性 SVG、§4.1 离线收成日报、§5.4 跨时代统一总仓范式、§5.5 渐进式 HMI 引导（禁用傻瓜预设）、§5.6 传家宝编年史二级入口与全 6 时代 65 页签映射 |
| [game1\_unified\_hmi\_design\_era1\_6\_guided.html](https://drive.google.com/file/d/1-6R9OHd5FcjWLtpdFqElGZNXa82QBSuI/view?usp=drivesdk) | `01_技术架构` | 新建并归档 | 全 6 时代可离线双击运行的单文件 HMI 交互原型（含 L1/L2 实景、L3 统一控制台、离线 16h 日报、3 步微引导、实时增量试算与 0 人瓶颈亮灯） |
| [跨时代全量数值平衡表（时代 1–6 · 84 天产速曲线与卡点核对）](https://docs.google.com/spreadsheets/d/1ltrpU0pTgnTV5J5Ax8iEOLq7U9fkqzZcN_etfvyDfog/edit) | `02_游戏策划` | 新建并核验 | 5 页签动态公式模型：6 时代 `1000:1` 量级总览（`1e5/s → 1e65/s`）、多乘区与图鉴 `AdditiveMul` Softcap、7 项防死锁与经济边界审计、84 天逐日几何产速曲线、36 项平滑卡点跨表核对（36/36 通过） |
| [专题详设：跨时代传家宝与文明编年史系统](https://docs.google.com/document/d/1HBdjcPfWrvEm90pqB361tI6fDX-UQs0ARyhX7qo_B6g/edit) | `02_游戏策划` | 新建并定稿 | 6 时代 24 席自定义传家宝铭牌、田园伴侣跨时代世家谱系、时代 2/5/6 陈列联动与 6 组情感共鸣（上限 `+30%`）、《84 天文明手账编年史》与轻数据契约（`HeirloomSlot ≤24` / `ChronicleEntry ≤200`） |
| [00\_第一阶段游戏内容总纲：从一亩农田到人类文明](https://docs.google.com/document/d/1DIkXauIFwzGCK-bqf56cqVG2KY1EPj8LYn2H6tAjzXA/edit) | `02_游戏策划` | 全量对齐 | 清理过时 v1.1 截断说明与 70 天旧时间轴，统一为 84 天（6×14 天）、修正转生天数（Day 45 / Day 73），补入四大核心统一原则、传家宝、HMI 规范与最新容量汇总（65 页签 / 1,120 科技 / 3,278 图鉴） |
| [01\_时代 1 详设策划案](https://docs.google.com/document/d/1gsdZkSkFQZCsJDGY_xH4b_lLpLl-58qubC7X5aLfFAY/edit) & [02\_时代 2 详设策划案](https://docs.google.com/document/d/14_g8QYb3pQ6aYEUQ1X_qiV8JMiYnB7ItBvT8-M87lG4/edit) | `02_游戏策划` | 节奏与总仓升级 | 时代 2 新增「庄园总仓与自由市集」（扩为 12 无序号页签，冰窖冷链归位页头）；时代 1–2 新增 `§2.5` 严格 AND 复合解锁总表（屏蔽时代 2 继承启动资金）、平滑货币门槛与离线收成日报说明 |
| [03\_时代 3](https://docs.google.com/document/d/1TpEeLkAVeO5QsUgZPd9JQR1cS1o_zhg5K6uEEASmTbM/edit) / [04\_时代 4](https://docs.google.com/document/d/1Qo3dV3EcxM9sSTXQOKoS8pHjBuBnQCFGRKWG1v1anfs/edit) / [05\_时代 5](https://docs.google.com/document/d/1C0XhHtwd1hPn2mtsFE43oQYkm1TVroN5qhST09uA_GI/edit) / [06\_时代 6](https://docs.google.com/document/d/1LHvXYjCZXi8Fpi6lhGFThuY-dVRwWqq4bu6BSwZCiBE/edit) | `02_游戏策划` | 统一收口 | 全部统一为 11 无序号页签（左侧 3 分组），每时代均建立统一「总仓与市集/交易终端」并拆分独立「科技」与「线索图鉴」页签，补齐 `§2.5` 防雪崩平滑解锁总表与离线收成日报说明 |

# **2\. 全案交叉核对与冲突排查结论**

已对架构方案、总纲、时代 1–6 详设案、HMI 规范、传家宝专题及 84 天数值表进行全量口径核对：

* **已修复的历史冲突（3 处）**：  
  * 清理了《00\_总纲》中过时的 v1.1 截断备注与 70 天旧时间轴（原时代 4–6 天数及转生 Day 32/59 与单时代详设冲突），现已全案严格对齐为 **84 天（6 × 14 天）**，一层转生固定 Day 45、二层转生固定 Day 73。  
  * 解决了现网 `Era2Console.tsx` 缺少统一总仓与市集（库存与 3 个直卖按钮分散在 5 页签）的问题，时代 1–6 现全部遵循同一套「总仓与市集」收口范式。  
  * 解决了现网 `era2/mod.rs` 松散 `OR` 触发 \+ 启动银币跳过门槛导致的"开局连环解锁多页签"以及前中期货币门槛过低断层问题，全 6 时代 `§2.5` 与数值平衡表 36 项卡点 100% 对齐。  
* **已验证一致的 6 项核心铁律（零遗漏、零冲突）**：  
  * 单一核心通用货币（`1000:1` 跨时代兑换）+ 基建/奇观/毕业大考 100% 纯货币与非消耗性 `CapabilityGate`；  
  * `WorkforcePool` 整数计数池 \+ 无独立人口页 \+ 具名大师/乡贤/名士/总督 `workforce_cost: 0`；  
  * 图鉴 `+2%/格` 严格执行同品类 `AdditiveMul` 软上限公式 `1 + IF(N<=50, N*0.02, 1 + (N-50)^0.65 * 0.04)`；  
  * 时代 1 防软死锁四件套（0 铜钱小萝卜兜底、第 4 块地后开市场降价、手收/手灌免人口、水井效率 `×0.85` 无小数人口）；  
  * 全时代采用「离线收成日报」与 4 项渐进式 HMI 引导（不做一键傻瓜预设、不弹强遮罩窗）；  
  * 自动原子存档落盘于 `<exe_dir>\saves\`，无手动存读档 UI。

# **3\. Antigravity 研发落地执行优先级清单**

## **P0：现网 v0.3.1 核心体验与节奏重构（时代 1 & 时代 2）**

* **重构 `crates/game-core` 页签解锁逻辑（`unlocked_tabs`）**：  
  * 将时代 1 与时代 2 的松散 `OR` 解锁全部替换为各时代 `§2.5` 的 **AND 复合能力锁**；  
  * 时代 2 起新增并校验 `era2_total_silver_earned`（本时代新增累计赚取银币，严禁计入时代 1 折算启动银币），同步更新平滑阶梯门槛（时代 1：`2.5k / 12k / 800k / 5M`；时代 2：`15k / 60k / 250k / 1M / 5M`），并用 `sim-cli` 重跑 28 天节奏验证。  
* **落地统一 HMI 组件库（`apps/web-console/src/components/hmi/`）**：  
  * 抽取共用 `UnifiedTopBar`（52px 粘性顶栏 \+ 锚定专注精力弹层 \+ WorkforcePool 弹层）、`SidebarNav`（204px 左侧 3 分组导航 \+ 实时状态徽标 \+ 可折叠系统设置）、`InPlaceWorkforceBar`、`HelpTip` 与 `Toast`；  
  * 升级 `styles.css` 为 4 色语义令牌 \+ 日间宣纸/护眼暗灰双主题 \+ 线性 SVG 图标 \+ `tabular-nums`；  
  * L1 补齐底部 2px 专注细条、悬停暂停 3 秒轮播与 180ms 单击防抖；L2 补齐停靠边缘自动翻转、双行分级按钮、动态条目深链直达 L3 与显式「控制台 ↗」入口。  
* **时代 2 落地「庄园总仓与自由市集」页签**：  
  * 新增统一总仓页签（聚合 6 类库存、饱和度滞销标红、自动锁留贵族单/加工原料、唯一「一键卖溢出品」），将 4 阶冰窖冷链从温室页迁入总仓页头，精简牧场/加工/工艺/温室页的冗余库存与分散直卖按钮。

## **P1：情感留存与渐进式引导闭环**

* **实现《离线收成日报》**：离线 `≥15 分钟` 触发 L1 温和琥珀提示，点击 L2/L3 呈现 3 秒扫读高光卡（总时长/沙漏/净收益 \+ 3 条可直达对应页签的高光事件 \+ `[收入囊中]`）。  
* **实现渐进式 HMI 引导（`§5.5`）**：新页签顶部 3 步微引导清单（做完即永久隐藏）、人力步进器与滑块的预期变化实时试算（Live Delta Preview）、0 人停摆/缺料/滞销的瓶颈自动亮灯胶囊。  
* **实现《跨时代传家宝与文明编年史系统》**：在 `SaveSnapshot` 新增 `heirlooms: Vec<HeirloomSlot>`（上限 24）与 `chronicles: Vec<ChronicleEntry>`（上限 200），在「线索图鉴」内增设二级切换视图「传家宝与编年史」，接入自定义命名封存、伴侣世家代际交接及时代 2/5/6 展馆共鸣加成。

## **P2：时代 3 研发准备（严格复用统一壳层）**

* 直接沿用统一 L3 壳层、11 无序号页签与「村落大仓与大集市」范式，按《03\_时代 3 详设策划案》与《84 天数值平衡表》推进。

