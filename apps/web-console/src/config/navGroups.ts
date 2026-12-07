import type { NavGroupDef } from "../components/hmi/SidebarNav";
import type { usePollingEngine } from "../hooks/usePollingEngine";

type EngineState = ReturnType<typeof usePollingEngine>;

export function buildActiveNavGroups(
  engine: EngineState,
  activeEra: "era1" | "era2" | "era3" | "era4" | "era5" | "era6",
): NavGroupDef[] {
  const { drawer } = engine;
  const readyHeirloomBadge =
    (drawer.hud.ready_heirloom_count ?? 0) > 0
      ? `封存${drawer.hud.ready_heirloom_count}`
      : null;

  if (activeEra === "era6") {
    const unlocked =
      engine.era6Overview?.unlocked_tabs ??
      drawer.era6_unlocked_tabs ??
      ["grid_fusion", "central_bank", "e6_compendium"];
    return [
      {
        title: "能源算力与前沿",
        items: [
          {
            id: "grid_fusion",
            label: "全球电网与核聚变",
            badge: engine.era6GridCompute ? `${engine.era6GridCompute.redundancy_pct.toFixed(0)}%` : "",
          },
          {
            id: "compute_scripts",
            label: "算力中心与嵌套脚本",
            badge: engine.era6GridCompute ? `${engine.era6GridCompute.unlocked_script_slots}/36` : "",
          },
          {
            id: "vertical_farm_genetics",
            label: "基因编辑与垂直农场",
            badge: engine.era6FarmUniversity ? `${engine.era6FarmUniversity.vertical_farm_layers}层` : "",
          },
          { id: "university_frontier", label: "大学城与前沿矩阵" },
        ].filter((it) => unlocked.includes(it.id)),
      },
      {
        title: "央行奇观与全球治理",
        items: [
          { id: "central_bank", label: "全球大仓与央行衍生品" },
          { id: "wonders_spark", label: "世界奇观与火种塔" },
          {
            id: "council_expedition",
            label: "全球理事会与禁区远征",
            badge: engine.era6CouncilExpedition ? `${engine.era6CouncilExpedition.max_stage_cleared}/150` : "",
          },
        ].filter((it) => unlocked.includes(it.id)),
      },
      {
        title: "重演时间线与图鉴",
        items: [
          { id: "reincarnation_challenges", label: "文明重演与星级挑战" },
          { id: "e6_tech", label: "文明科技" },
          { id: "e6_compendium", label: "线索图鉴", badge: readyHeirloomBadge ?? "" },
          { id: "timelines_multiverse", label: "多时间线与多元宇宙" },
        ].filter((it) => unlocked.includes(it.id)),
      },
    ];
  }

  if (activeEra === "era5") {
    const unlocked =
      engine.era5Overview?.unlocked_tabs ??
      drawer.era5_unlocked_tabs ??
      ["provinces", "imperial_warehouse", "e5_compendium"];
    return [
      {
        title: "行省与重工产线",
        items: [
          { id: "provinces", label: "六大生态行省", badge: engine.era5Provinces ? `${engine.era5Provinces.opened_count}/6` : "" },
          { id: "heavy_industry", label: "石化与稀金属重工" },
          { id: "railways_governors", label: "跨省铁路与总督AI" },
          { id: "wonders", label: "大工程与世界奇观" },
        ].filter((it) => unlocked.includes(it.id)),
      },
      {
        title: "期货外交与海陆军",
        items: [
          { id: "imperial_warehouse", label: "帝国大仓与期货终端" },
          { id: "cabinet_policy", label: "内阁政体与国策" },
          { id: "frontier", label: "百关铁血边疆", badge: drawer.hud.era5_frontier_stage ? `${drawer.hud.era5_frontier_stage}/100` : "" },
          { id: "diplomacy_museum", label: "外交谍战与博物院" },
          { id: "ocean_voyage", label: "大航海远洋舰队" },
        ].filter((it) => unlocked.includes(it.id)),
      },
      {
        title: "科技与收集总库",
        items: [
          { id: "e5_tech", label: "邦国科技" },
          { id: "e5_compendium", label: "线索图鉴", badge: readyHeirloomBadge ?? "" },
        ].filter((it) => unlocked.includes(it.id)),
      },
    ];
  }

  if (activeEra === "era4") {
    const unlocked =
      engine.era4Overview?.unlocked_tabs ??
      drawer.era4_unlocked_tabs ??
      ["city_grid", "trade_warehouse", "e4_compendium"];
    return [
      {
        title: "核心产线与空间",
        items: [
          { id: "city_grid", label: "城区网格与地价", badge: engine.era4Grid ? `${engine.era4Grid.size}×${engine.era4Grid.size}` : "" },
          { id: "steam_factories", label: "煤炭与蒸汽工厂", bottleneck: engine.era4Steam && engine.era4Steam.steam_bar_demand > engine.era4Steam.steam_bar_supply ? "缺汽" : null },
          { id: "print_luxury", label: "印刷报社与精密奢品" },
          { id: "scripting", label: "极客脚本中心" },
        ].filter((it) => unlocked.includes(it.id)),
      },
      {
        title: "经营金融与治理",
        items: [
          { id: "trade_warehouse", label: "商埠总仓与城邦贸易", bottleneck: engine.era4Trade?.warehouse_items.some((i) => i.sluggish) ? "滞销" : null },
          { id: "bank_bonds", label: "商会银行与债券" },
          { id: "guilds_notables", label: "六大行会与名士" },
          { id: "army_council", label: "正规军团与市政议会", badge: drawer.hud.era4_expedition_stage ? `${drawer.hud.era4_expedition_stage}/60` : "" },
        ].filter((it) => unlocked.includes(it.id)),
      },
      {
        title: "成长转生与收藏",
        items: [
          { id: "legacy_prestige", label: "薪火传承与迁都", badge: drawer.hud.era4_preview_legacy_points ? `+${drawer.hud.era4_preview_legacy_points}` : "" },
          { id: "e4_tech", label: "城镇科技" },
          { id: "e4_compendium", label: "线索图鉴", badge: readyHeirloomBadge ?? "" },
        ].filter((it) => unlocked.includes(it.id)),
      },
    ];
  }

  if (activeEra === "era3") {
    const e3Alloc = (id: string) =>
      engine.era3Overview?.workforce.allocations.find((a) => a.node_id === id)?.allocated ?? 0;
    const e3Idle = engine.era3Overview?.workforce.idle_count ?? 0;
    const unlocked =
      engine.era3Overview?.unlocked_tabs ??
      drawer.era3_unlocked_tabs ??
      ["wilderness", "market_warehouse", "e3_compendium"];
    return [
      {
        title: "核心产线",
        items: [
          { id: "wilderness", label: "8大野外地图", bottleneck: e3Idle > 0 && e3Alloc("miner") + e3Alloc("lumberjack") + e3Alloc("hunter") === 0 ? "0人停摆" : null },
          { id: "metallurgy", label: "冶金窑炉与铁匠", bottleneck: e3Idle > 0 && e3Alloc("smelter") + e3Alloc("blacksmith") === 0 ? "0人停摆" : null },
          { id: "hydro", label: "水力动能网", badge: drawer.hud.era3_hydro_kw ? `${drawer.hud.era3_hydro_kw}kW` : "", bottleneck: engine.era3Hydro && engine.era3Hydro.total_demand_kw > engine.era3Hydro.effective_output_kw ? "缺电" : null },
          { id: "shipping", label: "内河造船与航运" },
        ].filter((it) => unlocked.includes(it.id)),
      },
      {
        title: "经营与治理",
        items: [
          { id: "market_warehouse", label: "村落大仓与大集市", bottleneck: engine.era3Market?.items.some((g) => g.quantity > 0 && g.saturation_pct <= 50) ? "滞销" : null },
          { id: "civic", label: "酒馆民生与医馆" },
          { id: "research", label: "学堂科研与考古" },
          { id: "militia", label: "民兵清剿与村规", badge: drawer.hud.era3_combat_stage ? `${drawer.hud.era3_combat_stage}/40` : "" },
          { id: "governance", label: "政务台自动化" },
        ].filter((it) => unlocked.includes(it.id)),
      },
      {
        title: "成长与收藏",
        items: [
          { id: "e3_tech", label: "村落科技" },
          { id: "e3_compendium", label: "线索图鉴", badge: readyHeirloomBadge ?? "" },
        ].filter((it) => unlocked.includes(it.id)),
      },
    ];
  }

  if (activeEra === "era2") {
    const e2Alloc = (id: string) =>
      engine.era2Overview?.workforce.allocations.find((a) => a.node_id === id)?.allocated ?? 0;
    const e2Idle = engine.era2Overview?.workforce.idle_count ?? 0;
    const unlocked =
      engine.era2Overview?.unlocked_tabs ??
      drawer.era2_unlocked_tabs ??
      ["trusteeship", "livestock", "warehouse", "e2_compendium"];
    return [
      {
        title: "核心产线",
        items: [
          { id: "trusteeship", label: "农田托管", badge: "0占" },
          { id: "livestock", label: "牧场与百兽血统", badge: drawer.hud.era2_pending_count || "", bottleneck: e2Idle > 0 && e2Alloc("livestock") === 0 ? "0人停摆" : null },
          { id: "workshops", label: "四系加工坊", bottleneck: e2Idle > 0 && e2Alloc("workshops") === 0 ? "0人停摆" : null },
          { id: "cellar", label: "地下陈酿酒窖" },
          { id: "kitchen", label: "灶台料理与套餐" },
          { id: "crafts", label: "纺织印染与手工艺" },
          { id: "greenhouse", label: "温室蜂场与内部物流" },
        ].filter((it) => unlocked.includes(it.id)),
      },
      {
        title: "经营与事件",
        items: [
          { id: "warehouse", label: "庄园总仓与自由市集", badge: engine.era2Warehouse?.total_items || "", bottleneck: engine.era2Warehouse?.items.some((i) => i.saturation_pct <= 50) ? "滞销" : null },
          { id: "commerce", label: "订单沙龙与拍卖", badge: engine.era2Commerce?.salon_ready || engine.era2Commerce?.auction_ready ? "就绪" : "" },
          { id: "manor", label: "宅院装潢" },
        ].filter((it) => unlocked.includes(it.id)),
      },
      {
        title: "成长与收藏",
        items: [
          { id: "e2_tech", label: "工艺科技" },
          { id: "e2_compendium", label: "线索图鉴", badge: readyHeirloomBadge ?? "" },
        ].filter((it) => unlocked.includes(it.id)),
      },
    ];
  }

  const e1Alloc = (id: string) =>
    drawer.workforce.allocations.find((a) => a.node_id === id)?.allocated ?? 0;
  const unlockedTabs = drawer.unlocked_tabs?.length
    ? drawer.unlocked_tabs
    : ["farming", "inventory", "compendium"];
  return [
    {
      title: "核心产线",
      items: [
        { id: "farming", label: "农田与节气", badge: drawer.hud.pending_count || "", bottleneck: drawer.hud.workforce_idle > 0 && e1Alloc("farming") === 0 ? "0人停摆" : null },
        { id: "fishing", label: "溪畔垂钓", badge: drawer.hud.bottle_count ? `瓶 ${drawer.hud.bottle_count}` : "", bottleneck: drawer.hud.workforce_idle > 0 && e1Alloc("fishing") === 0 ? "0人停摆" : null },
        { id: "foraging", label: "荒野采集与伴侣", bottleneck: drawer.hud.workforce_idle > 0 && e1Alloc("foraging") === 0 ? "0人停摆" : null },
      ].filter((it) => unlockedTabs.includes(it.id)),
    },
    {
      title: "经营与事件",
      items: [
        { id: "inventory", label: "背包集市与物价", badge: `${drawer.hud.warehouse_used}/${drawer.hud.warehouse_capacity}`, bottleneck: (engine.inventory?.items.some((i) => i.sluggish) ?? false) ? "滞销" : null },
        { id: "tasks", label: "任务旅人与竞猜", badge: drawer.hud.claimable_tasks > 0 ? drawer.hud.claimable_tasks : drawer.hud.has_traveler ? "旅人" : "" },
        { id: "craft", label: "工具晒茶与生态", badge: `${drawer.hud.insects_discovered}/40` },
      ].filter((it) => unlockedTabs.includes(it.id)),
    },
    {
      title: "成长与收藏",
      items: [
        { id: "wonder", label: "育种嫁接与盆景" },
        { id: "tech", label: "农学科技" },
        { id: "compendium", label: "线索图鉴与丰收祭", badge: readyHeirloomBadge ?? "" },
      ].filter((it) => unlockedTabs.includes(it.id)),
    },
  ];
}
