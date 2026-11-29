import { useEffect, useState } from "react";

interface HudSummary {
  skin_id: string;
  season_label: string;
  rate_display: string;
  focus_pct: number;
  pending_count: number;
  coin_display: string;
}

const DEFAULT_HUD: HudSummary = {
  skin_id: "ime",
  season_label: "立春",
  rate_display: "1.2/s",
  focus_pct: 86,
  pending_count: 1,
  coin_display: "0",
};

function getRoute(): "l1" | "l2" | "l3" {
  const hash = window.location.hash.replace(/^#\/?/, "");
  if (hash === "l1") return "l1";
  if (hash === "l2") return "l2";
  return "l3";
}

export function App() {
  const [route, setRoute] = useState<"l1" | "l2" | "l3">(getRoute);
  const [hud] = useState<HudSummary>(DEFAULT_HUD);

  useEffect(() => {
    const onHashChange = () => setRoute(getRoute());
    window.addEventListener("hashchange", onHashChange);
    return () => window.removeEventListener("hashchange", onHashChange);
  }, []);

  if (route === "l1") {
    return (
      <div className="l1-bar">
        <span>拼 | {hud.season_label} · {hud.rate_display}</span>
        <span>充能 {hud.focus_pct}% · 待收({hud.pending_count})</span>
      </div>
    );
  }

  if (route === "l2") {
    return (
      <div className="l2-drawer">
        <div className="l2-actions">
          <button className="btn-plain">[一键收种]</button>
          <button className="btn-plain">[补种队列]</button>
          <button className="btn-plain">[专注过载]</button>
          <button className="btn-plain">[溪畔垂钓]</button>
          <button className="btn-plain">[迷你任务]</button>
          <button className="btn-plain">[切换皮肤]</button>
        </div>
        <div>铜钱: {hud.coin_display} | 产率: {hud.rate_display} | 专注: {hud.focus_pct}%</div>
      </div>
    );
  }

  return (
    <div className="l3-shell">
      <h2>Ops Telemetry Console (v0.1 Skeleton)</h2>
      <p>Local-First BI 伪装控制台占位页（#/l1 浮条 · #/l2 抽屉 · #/l3 控制台）</p>
      <table className="l3-table">
        <thead>
          <tr>
            <th>指标节点</th>
            <th>状态</th>
            <th>实时值</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td>农田生产管线</td>
            <td>{hud.season_label} / 运行中</td>
            <td>{hud.rate_display}</td>
          </tr>
          <tr>
            <td>专注能量槽（GetLastInputInfo）</td>
            <td>活跃充能</td>
            <td>{hud.focus_pct}%</td>
          </tr>
          <tr>
            <td>铜钱储备</td>
            <td>正常</td>
            <td>{hud.coin_display}</td>
          </tr>
        </tbody>
      </table>
    </div>
  );
}
