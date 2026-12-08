import { useEffect, useState } from "react";
import { setCaptureExcluded } from "./tauriBridge";
import { Era1Console } from "./Era1Console";
import { Era2Console, Era2Tab } from "./Era2Console";
import { Era3Console, Era3Tab } from "./Era3Console";
import { Era4Console, Era4TabId } from "./Era4Console";
import { Era5Console, Era5TabId } from "./Era5Console";
import { Era6Console, Era6TabId } from "./Era6Console";
import { OfflineDigestCard } from "./components/hmi/OfflineDigestCard";
import { SidebarNav } from "./components/hmi/SidebarNav";
import { GlobalToast } from "./components/hmi/ToastAndFloatGain";
import { UnifiedTopBar } from "./components/hmi/UnifiedTopBar";
import { buildActiveNavGroups } from "./config/navGroups";
import { Era1TabId, EraMode, usePollingEngine } from "./hooks/usePollingEngine";
import { L1BarView } from "./views/L1BarView";
import { L2DrawerView } from "./views/L2DrawerView";

export function App() {
  const engine = usePollingEngine();
  const {
    route,
    authError,
    hud,
    drawer,
    saveStatus,
    tickerTick,
    setL1HoverPaused,
    sensor,
    changeSensorMode,
    toast,
    showToast,
    eraMode,
    setEraMode,
    l3Tab,
    setL3Tab,
    era2Tab,
    setEra2Tab,
    era3Tab,
    setEra3Tab,
    era4Tab,
    setEra4Tab,
    era5Tab,
    setEra5Tab,
    era6Tab,
    setEra6Tab,
    refreshDrawer,
    refreshHeirloom,
    execCommand,
    runQuickAction,
  } = engine;

  const [captureExcluded, setCaptureExcludedState] = useState<boolean>(true);
  const [silentSlacking, setSilentSlacking] = useState<boolean>(() => {
    try {
      return localStorage.getItem("game1_silent_slacking") === "1";
    } catch {
      return false;
    }
  });
  const [themeDim, setThemeDim] = useState<boolean>(() => {
    try {
      return localStorage.getItem("game1_theme_dim") === "1";
    } catch {
      return false;
    }
  });

  useEffect(() => {
    document.body.classList.toggle("theme-dim", themeDim);
    document.body.classList.toggle("l3-body", route === "l3");
    try {
      localStorage.setItem("game1_theme_dim", themeDim ? "1" : "0");
    } catch {
      // ignore storage errors
    }
  }, [themeDim, route]);

  useEffect(() => {
    try {
      localStorage.setItem("game1_silent_slacking", silentSlacking ? "1" : "0");
    } catch {
      // ignore storage errors
    }
  }, [silentSlacking]);

  if (route === "l1") {
    return (
      <L1BarView
        hud={hud}
        saveStatus={saveStatus}
        tickerTick={tickerTick}
        sensor={sensor}
        silentSlacking={silentSlacking}
        onChangeSensorMode={(next) => void changeSensorMode(next)}
        onHoverPausedChange={setL1HoverPaused}
      />
    );
  }

  if (route === "l2") {
    return (
      <L2DrawerView
        drawer={drawer}
        saveStatus={saveStatus}
        sensor={sensor}
        onChangeSensorMode={(next) => void changeSensorMode(next)}
        onRunQuickAction={runQuickAction}
        onExecCommand={execCommand}
      />
    );
  }

  const jumpToTab = (era: EraMode, tab: string) => {
    setEraMode(era);
    if (era === "era6") {
      setEra6Tab(tab as Era6TabId);
    } else if (era === "era5") {
      setEra5Tab(tab as Era5TabId);
    } else if (era === "era4") {
      setEra4Tab(tab as Era4TabId);
    } else if (era === "era3") {
      setEra3Tab(tab as Era3Tab);
    } else if (era === "era2") {
      setEra2Tab(tab as Era2Tab);
    } else {
      setL3Tab(tab as Era1TabId);
    }
  };

  const unlockedTabs = drawer.unlocked_tabs?.length
    ? drawer.unlocked_tabs
    : ["farming", "inventory", "compendium"];
  const activeEra1Tab = (unlockedTabs.includes(l3Tab) ? l3Tab : "farming") as Era1TabId;

  const isEra6Active = Boolean(drawer.hud.era6_unlocked && eraMode === "era6");
  const isEra5Active = Boolean(drawer.hud.era5_unlocked && eraMode === "era5");
  const isEra4Active = Boolean(drawer.hud.era4_unlocked && eraMode === "era4");
  const isEra3Active = Boolean(drawer.hud.era3_unlocked && eraMode === "era3");
  const isEra2Active = Boolean(drawer.hud.era2_unlocked && eraMode === "era2");
  const activeEraKey: EraMode = isEra6Active
    ? "era6"
    : isEra5Active
      ? "era5"
      : isEra4Active
        ? "era4"
        : isEra3Active
          ? "era3"
          : isEra2Active
            ? "era2"
            : "era1";

  const activeNavTab =
    activeEraKey === "era6"
      ? era6Tab
      : activeEraKey === "era5"
        ? era5Tab
        : activeEraKey === "era4"
          ? era4Tab
          : activeEraKey === "era3"
            ? era3Tab
            : activeEraKey === "era2"
              ? era2Tab
              : activeEra1Tab;

  return (
    <div className="hmi-shell">
      <UnifiedTopBar
        eraMode={eraMode}
        onChangeEra={setEraMode}
        drawer={drawer}
        era2Overview={engine.era2Overview}
        era3Overview={engine.era3Overview}
        era4Overview={engine.era4Overview}
        era5Overview={engine.era5Overview}
        era6Overview={engine.era6Overview}
        heirloomPanel={engine.heirloomPanel}
        festivalCompleted={Boolean(engine.compendiumPanel?.endgame.festival_completed)}
        expoCompleted={Boolean(engine.era2Compendium?.expo_completed)}
        townCharterCompleted={Boolean(engine.era3Progression?.town_charter_completed)}
        foundingExpoCompleted={Boolean(engine.era4Progression?.founding_expo_completed)}
        electrificationCharterCompleted={Boolean(engine.era5Compendium?.electrification_charter_completed)}
        themeDim={themeDim}
        onToggleTheme={() => setThemeDim((v) => !v)}
        onCommand={async (cmd, ft, evt) => {
          await execCommand(cmd, ft, evt);
        }}
        onJumpTab={jumpToTab}
      />

      <div className="hmi-body">
        <SidebarNav
          groups={buildActiveNavGroups(engine, activeEraKey)}
          activeTab={activeNavTab}
          onSelectTab={(tabId) => jumpToTab(activeEraKey, tabId)}
          nextUnlockHint={
            activeEraKey === "era6"
              ? drawer.era6_next_unlock_hint ?? engine.era6Overview?.next_unlock_hint
              : activeEraKey === "era5"
                ? drawer.era5_next_unlock_hint ?? engine.era5Overview?.next_unlock_hint
                : activeEraKey === "era4"
                  ? drawer.era4_next_unlock_hint ?? engine.era4Overview?.next_unlock_hint
                  : activeEraKey === "era3"
                    ? drawer.era3_next_unlock_hint ?? engine.era3Overview?.next_unlock_hint
                    : activeEraKey === "era2"
                      ? drawer.era2_next_unlock_hint ?? drawer.hud.era2_highlight_hint
                      : drawer.next_unlock_hint
          }
          unlockRoadmap={
            activeEraKey === "era6"
              ? drawer.era6_unlock_roadmap
              : activeEraKey === "era5"
                ? drawer.era5_unlock_roadmap
                : activeEraKey === "era4"
                  ? drawer.era4_unlock_roadmap
                  : activeEraKey === "era3"
                    ? drawer.era3_unlock_roadmap
                    : activeEraKey === "era2"
                      ? drawer.era2_unlock_roadmap
                      : drawer.era1_unlock_roadmap
          }
          captureExcluded={captureExcluded}
          onToggleCaptureExcluded={(next) => {
            setCaptureExcludedState(next);
            void setCaptureExcluded(next);
            showToast(next ? "已开启防截屏/投屏隐形" : "已关闭防截屏隐形");
          }}
          themeDim={themeDim}
          onToggleTheme={setThemeDim}
          silentSlacking={silentSlacking}
          onToggleSilentSlacking={setSilentSlacking}
          sensorMode={sensor}
          onChangeSensorMode={(next) => void changeSensorMode(next)}
          saveStatus={saveStatus}
        />

        <main className="hmi-workspace">
          {authError && (
            <div className="save-error-banner" role="alert" style={{ marginBottom: 12 }}>
              <strong>会话令牌缺失或已失效</strong>
              <span>请通过桌面浮条或托盘重新打开控制台以获取会话令牌</span>
            </div>
          )}
          {drawer.last_offline_report?.show_digest && (
            <OfflineDigestCard
              report={drawer.last_offline_report}
              onNavigate={jumpToTab}
              onDismiss={() => void execCommand({ cmd: "dismiss_offline_digest" })}
            />
          )}
          {isEra6Active ? (
            <Era6Console
              activeTab={era6Tab}
              overview={engine.era6Overview}
              gridCompute={engine.era6GridCompute}
              bankWarehouse={engine.era6BankWarehouse}
              farmUniversity={engine.era6FarmUniversity}
              prestigeTimelines={engine.era6PrestigeTimelines}
              councilExpedition={engine.era6CouncilExpedition}
              wondersSpark={engine.era6WondersSpark}
              tech={engine.era6Tech}
              compendium={engine.era6Compendium}
              heirloomPanel={engine.heirloomPanel}
              onRefreshHeirloom={refreshHeirloom}
              onCommand={execCommand}
            />
          ) : isEra5Active ? (
            <Era5Console
              activeTab={era5Tab}
              overview={engine.era5Overview}
              provinces={engine.era5Provinces}
              futuresWarehouse={engine.era5FuturesWarehouse}
              heavyIndustry={engine.era5HeavyIndustry}
              railwaysGovernors={engine.era5RailwaysGovernors}
              cabinetPolicy={engine.era5CabinetPolicy}
              diplomacyMuseum={engine.era5DiplomacyMuseum}
              oceanVoyage={engine.era5OceanVoyage}
              frontier={engine.era5Frontier}
              wonders={engine.era5Wonders}
              tech={engine.era5Tech}
              compendium={engine.era5Compendium}
              heirloomPanel={engine.heirloomPanel}
              onRefreshHeirloom={refreshHeirloom}
              onCommand={execCommand}
            />
          ) : isEra4Active ? (
            <Era4Console
              activeTab={era4Tab}
              overview={engine.era4Overview}
              grid={engine.era4Grid}
              steam={engine.era4Steam}
              trade={engine.era4Trade}
              bank={engine.era4Bank}
              prestige={engine.era4Prestige}
              scripting={engine.era4Scripting}
              guilds={engine.era4Guilds}
              notables={engine.era4Notables}
              printLuxury={engine.era4PrintLuxury}
              militaryCouncil={engine.era4MilitaryCouncil}
              progression={engine.era4Progression}
              heirloomPanel={engine.heirloomPanel}
              onRefreshHeirloom={refreshHeirloom}
              onCommand={execCommand}
            />
          ) : isEra3Active ? (
            <Era3Console
              activeTab={era3Tab}
              overview={engine.era3Overview}
              wilderness={engine.era3Wilderness}
              metallurgy={engine.era3Metallurgy}
              shipping={engine.era3Shipping}
              market={engine.era3Market}
              hydro={engine.era3Hydro}
              civic={engine.era3Civic}
              research={engine.era3Research}
              militia={engine.era3Militia}
              governance={engine.era3Governance}
              progression={engine.era3Progression}
              heirloomPanel={engine.heirloomPanel}
              onRefreshHeirloom={refreshHeirloom}
              onCommand={execCommand}
            />
          ) : isEra2Active ? (
            <Era2Console
              activeTab={era2Tab}
              onTabChange={setEra2Tab}
              overview={engine.era2Overview}
              trusteeship={engine.era2Trusteeship}
              livestock={engine.era2Livestock}
              workshops={engine.era2Workshops}
              cellar={engine.era2Cellar}
              kitchen={engine.era2Kitchen}
              crafts={engine.era2Crafts}
              greenhouse={engine.era2Greenhouse}
              warehouse={engine.era2Warehouse}
              commerce={engine.era2Commerce}
              manor={engine.era2Manor}
              techPanel={engine.era2Tech}
              compendiumPanel={engine.era2Compendium}
              heirloomPanel={engine.heirloomPanel}
              onRefreshHeirloom={refreshHeirloom}
              onCommand={execCommand}
            />
          ) : (
            <Era1Console
              activeTab={activeEra1Tab}
              drawer={drawer}
              farming={engine.farming}
              fishing={engine.fishing}
              inventory={engine.inventory}
              tasksPanel={engine.tasksPanel}
              techPanel={engine.techPanel}
              ecologyPanel={engine.ecologyPanel}
              foragingPanel={engine.foragingPanel}
              companionsPanel={engine.companionsPanel}
              craftPanel={engine.craftPanel}
              wonderPanel={engine.wonderPanel}
              compendiumPanel={engine.compendiumPanel}
              heirloomPanel={engine.heirloomPanel}
              onRefreshHeirloom={refreshHeirloom}
              onSwitchEra={setEraMode}
              onCommand={execCommand}
              refreshDrawer={refreshDrawer}
            />
          )}
        </main>
      </div>
      <GlobalToast toast={toast} />
    </div>
  );
}
