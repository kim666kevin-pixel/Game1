import { useState } from "react";
import type { DrawerQuickDto, GameCommand, WorkforceOverviewDto } from "../../tauriBridge";
import { sendGameCommand } from "../../tauriBridge";
import { StarIcon } from "./Icons";

interface InPlaceWorkforceBarProps {
  nodeId: string;
  label: string;
  era?: "era1" | "era2" | "era3" | "era4" | "era5" | "era6";
  drawer?: DrawerQuickDto;
  workforce?: WorkforceOverviewDto;
  onRefresh?: () => void;
  onDone?: () => Promise<void> | void;
  onCommand?: (cmd: Record<string, unknown>) => Promise<unknown> | void;
  masterName?: string | null;
  deltaPreview?: (delta: number, nextCount: number) => string;
}

export function InPlaceWorkforceBar({
  nodeId,
  label,
  era = "era1",
  drawer,
  workforce,
  onRefresh,
  onDone,
  onCommand,
  masterName,
  deltaPreview,
}: InPlaceWorkforceBarProps) {
  const [hoverDelta, setHoverDelta] = useState<number | null>(null);
  const wf = workforce ?? drawer?.workforce;
  const info = wf?.allocations.find((a) => a.node_id === nodeId);
  const allocated = info?.allocated ?? 0;
  const cap = info?.cap ?? 0;
  const idle = wf?.idle_count ?? 0;
  const allocCmd =
    era === "era6"
      ? "allocate_era6_workforce"
      : era === "era5"
        ? "allocate_era5_workforce"
        : era === "era4"
          ? "allocate_era4_workforce"
          : era === "era3"
            ? "allocate_era3_workforce"
            : era === "era2"
              ? "allocate_era2_workforce"
              : "allocate_workforce";
  const fillCmd =
    era === "era6"
      ? "fill_era6_workforce"
      : era === "era5"
        ? "fill_era5_workforce"
        : era === "era4"
          ? "fill_era4_workforce"
          : era === "era3"
            ? "fill_era3_workforce"
            : era === "era2"
              ? "fill_era2_workforce"
              : "fill_workforce";

  const dispatch = async (cmd: Record<string, unknown>) => {
    if (onCommand) {
      await onCommand(cmd);
    } else {
      await sendGameCommand(cmd as GameCommand);
    }
    if (onDone) await onDone();
    if (onRefresh) onRefresh();
  };

  const maxFillDelta = cap > 0 ? Math.min(idle, cap - allocated) : idle;
  const previewText = (() => {
    if (hoverDelta === null) return null;
    const nextCount = Math.max(0, allocated + hoverDelta);
    if (deltaPreview) return deltaPreview(hoverDelta, nextCount);
    const sign = hoverDelta > 0 ? `+${hoverDelta}` : `${hoverDelta}`;
    if (allocated === 0 && hoverDelta > 0) {
      return `${sign}人 → 产线启动 (${nextCount}人)`;
    }
    if (nextCount === 0) {
      return `${sign}人 → 产线将停摆`;
    }
    return `${sign}人 → ${nextCount}人协同`;
  })();

  return (
    <div className="inplace-wf-bar tabular">
      {masterName && (
        <span className="hmi-master-badge" title="大师/帮工 0 人力占用">
          <StarIcon size={11} />
          {masterName}（0占）
        </span>
      )}
      {allocated === 0 && idle > 0 && (
        <span className="wf-bottleneck-pill" title="当前 0 人驻扎，点击 [+] 即可启动产线">
          0人停摆
        </span>
      )}
      <span>
        {label} <strong>{allocated}</strong>
        {cap > 0 ? `/${cap}` : ""} 人
      </span>
      <button
        type="button"
        className="btn-tiny pressable"
        disabled={allocated <= 0}
        onMouseEnter={() => setHoverDelta(-1)}
        onMouseLeave={() => setHoverDelta(null)}
        onClick={() => void dispatch({ cmd: allocCmd, node_id: nodeId, delta: -1 })}
      >
        -
      </button>
      <button
        type="button"
        className="btn-tiny pressable"
        disabled={idle <= 0 || (cap > 0 && allocated >= cap)}
        title={idle <= 0 ? "无空闲人力，请点击顶栏扩建居所/宿舍" : "增派 1 人"}
        onMouseEnter={() => setHoverDelta(1)}
        onMouseLeave={() => setHoverDelta(null)}
        onClick={() => void dispatch({ cmd: allocCmd, node_id: nodeId, delta: 1 })}
      >
        +
      </button>
      <button
        type="button"
        className="btn-tiny pressable"
        disabled={idle <= 0 || (cap > 0 && allocated >= cap)}
        onMouseEnter={() => {
          if (maxFillDelta > 0) setHoverDelta(maxFillDelta);
        }}
        onMouseLeave={() => setHoverDelta(null)}
        onClick={() => void dispatch({ cmd: fillCmd, node_id: nodeId })}
      >
        满编
      </button>
      {previewText && (
        <span className={`wf-delta-preview ${hoverDelta && hoverDelta < 0 ? "neg" : "pos"}`}>
          {previewText}
        </span>
      )}
    </div>
  );
}
