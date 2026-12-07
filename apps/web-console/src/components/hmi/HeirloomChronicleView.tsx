import { useState } from "react";
import type { GameCommand, HeirloomChroniclePanelDto } from "../../tauriBridge";

interface HeirloomChronicleViewProps {
  panel: HeirloomChroniclePanelDto | null;
  onCommand: (cmd: GameCommand) => Promise<unknown> | void;
  onRefresh: () => void;
}

const GEN_LABELS = ["", "初代", "二世", "三世", "四世", "五世", "六世"];

function formatDate(tsMs: number): string {
  if (!tsMs || tsMs <= 0) return "开荒纪元";
  try {
    const d = new Date(tsMs);
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, "0");
    const day = String(d.getDate()).padStart(2, "0");
    return `${y}-${m}-${day}`;
  } catch {
    return "纪元记录";
  }
}

function downloadBlob(filename: string, content: string, mime: string) {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
}

function escapeXml(str: string): string {
  return str
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

export function HeirloomChronicleView({
  panel,
  onCommand,
  onRefresh,
}: HeirloomChronicleViewProps) {
  const [eraFilter, setEraFilter] = useState<number>(0);
  const [nameInputs, setNameInputs] = useState<Record<string, string>>({});
  const [lineageInputs, setLineageInputs] = useState<Record<string, string>>({});

  if (!panel) {
    return (
      <div className="panel-card">
        <p className="muted-line">正在载入传家宝陈列馆与文明编年史...</p>
      </div>
    );
  }

  const sealedCount = panel.slots.filter((s) => s.status === "sealed").length;
  const readySlots = panel.slots.filter((s) => s.status === "ready");
  const filteredSlots = panel.slots.filter((s) => eraFilter === 0 || s.era === eraFilter);

  const sealOne = async (slotId: string, fallbackName: string) => {
    const customName = (nameInputs[slotId] ?? fallbackName).trim() || fallbackName;
    await onCommand({ cmd: "seal_heirloom", slot_id: slotId, custom_name: customName });
    onRefresh();
  };

  const renameLineage = async (companionId: string, fallbackName: string) => {
    const familyName = (lineageInputs[companionId] ?? fallbackName).trim();
    if (!familyName) return;
    await onCommand({
      cmd: "rename_companion_lineage",
      companion_id: companionId,
      family_name: familyName,
    });
    onRefresh();
  };

  const exportMarkdown = () => {
    const lines: string[] = [
      "# 从一亩农田到人类文明 · 84 天文明手账编年史",
      "",
      `- 已封存传家宝：${sealedCount}/24`,
      `- 激活情感共鸣：${panel.active_resonance_count}/6（温情加成 +${panel.warm_bonus_pct}%）`,
      `- 时代 2 宅院陈列联动：+${panel.manor_comfort_bonus} 舒适度`,
      "",
      "## 田园伴侣世家谱系",
      ...panel.lineages.map(
        (l) => `- **${l.family_name}${GEN_LABELS[l.generation] ?? "传人"}**（${l.companion_id}）`,
      ),
      "",
      "## 已封存传家宝铭牌",
      ...panel.slots
        .filter((s) => s.status === "sealed")
        .map(
          (s) =>
            `- [时代 ${s.era}] **${s.custom_name ?? s.default_name}**（${s.title} · ${formatDate(s.sealed_at_ts ?? 0)}）— ${s.metadata_summary ?? ""}`,
        ),
      "",
      "## 文明编年史时间轴",
      ...panel.chronicles.map((c) => `- **${formatDate(c.ts_ms)} · 时代 ${c.era}**：${c.text}`),
    ];
    downloadBlob("Game1_文明编年史纪念长卷.md", lines.join("\n"), "text/markdown;charset=utf-8");
  };

  const exportSvgScroll = () => {
    const sealed = panel.slots.filter((s) => s.status === "sealed").slice(0, 12);
    const chrons = panel.chronicles.slice(0, 18);
    const h = 220 + sealed.length * 24 + chrons.length * 22;
    const rows: string[] = [
      `<svg xmlns="http://www.w3.org/2000/svg" width="840" height="${h}" viewBox="0 0 840 ${h}">`,
      `<rect width="840" height="${h}" fill="#F5F7F3" stroke="#C5D2BE" stroke-width="2"/>`,
      `<text x="36" y="48" font-family="Microsoft YaHei, sans-serif" font-size="22" font-weight="700" fill="#1F5E34">从一亩农田到人类文明 · 文明手账纪念长卷</text>`,
      `<text x="36" y="76" font-family="Microsoft YaHei, sans-serif" font-size="13" fill="#5B695B">传家宝 ${sealedCount}/24 · 情感共鸣 ${panel.active_resonance_count}/6 (+${panel.warm_bonus_pct}%) · 时代 2 宅院联动 +${panel.manor_comfort_bonus} 舒适度</text>`,
      `<line x1="36" y1="92" x2="804" y2="92" stroke="#DDE5DA" stroke-width="1"/>`,
      `<text x="36" y="122" font-family="Microsoft YaHei, sans-serif" font-size="15" font-weight="700" fill="#2A7844">传家宝铭牌</text>`,
    ];
    let y = 148;
    for (const s of sealed) {
      rows.push(
        `<text x="44" y="${y}" font-family="Microsoft YaHei, sans-serif" font-size="12" fill="#243026">• [时代 ${s.era}] ${escapeXml(s.custom_name ?? s.default_name)}（${escapeXml(s.title)}） — ${escapeXml(formatDate(s.sealed_at_ts ?? 0))}</text>`,
      );
      y += 24;
    }
    y += 12;
    rows.push(
      `<text x="36" y="${y}" font-family="Microsoft YaHei, sans-serif" font-size="15" font-weight="700" fill="#2A7844">文明编年史</text>`,
    );
    y += 26;
    for (const c of chrons) {
      rows.push(
        `<text x="44" y="${y}" font-family="Microsoft YaHei, sans-serif" font-size="12" fill="#3B473C">${escapeXml(formatDate(c.ts_ms))} · 时代 ${c.era} · ${escapeXml(c.text)}</text>`,
      );
      y += 22;
    }
    rows.push(`</svg>`);
    downloadBlob("Game1_宣纸风纪念长卷.svg", rows.join("\n"), "image/svg+xml;charset=utf-8");
  };

  return (
    <div className="panel-grid">
      {/* 1. 待封存高亮区 */}
      {readySlots.length > 0 && (
        <div
          className="panel-card"
          style={{
            gridColumn: "1 / -1",
            background: "var(--amber-50)",
            borderColor: "var(--amber-border)",
          }}
        >
          <div className="card-head-row">
            <h3 style={{ color: "var(--amber-600)" }}>
              ✨ 可封存传家宝（{readySlots.length} 件待铭刻 · 免费封存、跨转生永久保留）
            </h3>
          </div>
          <div className="heirloom-ready-list">
            {readySlots.map((s) => (
              <div key={s.slot_id} className="heirloom-ready-row">
                <div>
                  <strong>
                    [时代 {s.era}] {s.title}
                  </strong>
                  <div className="muted-line">{s.condition_desc}</div>
                </div>
                <div className="action-row">
                  <input
                    type="text"
                    className="hmi-inline-input"
                    value={nameInputs[s.slot_id] ?? s.default_name}
                    maxLength={24}
                    placeholder={s.default_name}
                    onChange={(e) =>
                      setNameInputs((prev) => ({ ...prev, [s.slot_id]: e.target.value }))
                    }
                    onKeyDown={(e) => {
                      if (e.key === "Enter") {
                        void sealOne(s.slot_id, s.default_name);
                      }
                    }}
                  />
                  <button
                    type="button"
                    className="btn-primary-hmi btn-tiny pressable"
                    onClick={() => void sealOne(s.slot_id, s.default_name)}
                  >
                    永久封存
                  </button>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* 2. 伴侣世家谱系 */}
      <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
        <div className="card-head-row">
          <h3>田园伴侣 · 跨时代世家谱系</h3>
          <span className="muted-line">
            宅院陈列联动：+{panel.manor_comfort_bonus} 舒适度 · 情感共鸣 {panel.active_resonance_count}/6（+
            {panel.warm_bonus_pct}%）
          </span>
        </div>
        <div className="lineage-grid">
          {panel.lineages.map((l) => (
            <div key={l.companion_id} className="lineage-card">
              <div>
                <strong>
                  {l.family_name}
                  {GEN_LABELS[l.generation] ?? "传人"}
                </strong>
                <span className="muted-line" style={{ marginLeft: 6 }}>
                  （{l.companion_id === "dog" ? "寻宝犬" : l.companion_id === "cat" ? "捕鼠猫" : "信鸽"} · 第{" "}
                  {l.generation} 代）
                </span>
              </div>
              <div className="action-row" style={{ marginTop: 6 }}>
                <input
                  type="text"
                  className="hmi-inline-input"
                  style={{ width: 110 }}
                  value={lineageInputs[l.companion_id] ?? l.family_name}
                  maxLength={16}
                  onChange={(e) =>
                    setLineageInputs((prev) => ({ ...prev, [l.companion_id]: e.target.value }))
                  }
                />
                <button
                  type="button"
                  className="btn-tiny"
                  onClick={() => void renameLineage(l.companion_id, l.family_name)}
                >
                  定姓
                </button>
              </div>
            </div>
          ))}
        </div>
      </div>

      {/* 3. 24 席传家宝陈列柜 */}
      <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
        <div className="card-head-row">
          <h3>传家宝陈列柜（{sealedCount}/24 席）</h3>
          <div className="action-row">
            {[0, 1, 2, 3, 4, 5, 6].map((era) => (
              <button
                key={era}
                type="button"
                className={`btn-tiny ${eraFilter === era ? "active" : ""}`}
                onClick={() => setEraFilter(era)}
              >
                {era === 0 ? "全部" : `时代 ${era}`}
              </button>
            ))}
          </div>
        </div>
        <div className="heirloom-grid">
          {filteredSlots.map((s) => (
            <div key={s.slot_id} className={`heirloom-card ${s.status}`}>
              <div className="card-head-row">
                <span className="muted-line">时代 {s.era}</span>
                <span className={`heirloom-badge ${s.status}`}>
                  {s.status === "sealed" ? "已封存" : s.status === "ready" ? "待封存" : "未解锁"}
                </span>
              </div>
              <strong style={{ display: "block", marginTop: 4 }}>
                {s.status === "sealed" ? s.custom_name ?? s.default_name : s.title}
              </strong>
              <p className="muted-line" style={{ marginTop: 2 }}>
                {s.status === "sealed"
                  ? `${s.title} · ${formatDate(s.sealed_at_ts ?? 0)}`
                  : s.condition_desc}
              </p>
              {s.metadata_summary && (
                <p className="muted-line" style={{ marginTop: 2, color: "var(--sage-600)" }}>
                  {s.metadata_summary}
                </p>
              )}
            </div>
          ))}
        </div>
      </div>

      {/* 4. 6 组跨时代情感共鸣 */}
      <div className="panel-card">
        <h3>跨时代情感共鸣（上限 +30%）</h3>
        <div className="resonance-list">
          {panel.resonances.map((r) => (
            <div key={r.id} className={`resonance-row ${r.active ? "active" : ""}`}>
              <div className="card-head-row">
                <strong>{r.name}</strong>
                <span className="muted-line">{r.active ? "已激活 ✓" : "未集齐"}</span>
              </div>
              <p className="muted-line" style={{ margin: "2px 0" }}>
                {r.inscription}
              </p>
              <span style={{ fontSize: 11, color: r.active ? "var(--sage-600)" : "var(--text-muted)" }}>
                {r.effect_desc}
              </span>
            </div>
          ))}
        </div>
      </div>

      {/* 5. 文明手账编年史 */}
      <div className="panel-card">
        <div className="card-head-row">
          <h3>84 天文明手账编年史（{panel.chronicles.length}/200）</h3>
          <div className="action-row">
            <button type="button" className="btn-tiny" onClick={exportMarkdown}>
              导出 MD
            </button>
            <button type="button" className="btn-tiny" onClick={exportSvgScroll}>
              导出长卷 SVG
            </button>
          </div>
        </div>
        <div className="chronicle-timeline">
          {panel.chronicles.length === 0 ? (
            <p className="muted-line">暂无编年史记录</p>
          ) : (
            panel.chronicles.map((c, idx) => (
              <div key={`${c.ts_ms}-${idx}`} className="chronicle-row">
                <span className="chronicle-date tabular">
                  {formatDate(c.ts_ms)} · E{c.era}
                </span>
                <span>{c.text}</span>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
