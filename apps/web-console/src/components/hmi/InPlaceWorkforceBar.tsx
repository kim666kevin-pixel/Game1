import type { DrawerQuickDto, GameCommand, WorkforceOverviewDto } from "../../tauriBridge";
import { sendGameCommand } from "../../tauriBridge";
import { StarIcon } from "./Icons";

interface InPlaceWorkforceBarProps {
  nodeId: string;
  label: string;
  era?: "era1" | "era2" | "era3";
  drawer?: DrawerQuickDto;
  workforce?: WorkforceOverviewDto;
  onRefresh?: () => void;
  onDone?: () => Promise<void> | void;
  onCommand?: (cmd: Record<string, unknown>) => Promise<unknown> | void;
  masterName?: string | null;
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
}: InPlaceWorkforceBarProps) {
  const wf = workforce ?? drawer?.workforce;
  const info = wf?.allocations.find((a) => a.node_id === nodeId);
  const allocated = info?.allocated ?? 0;
  const cap = info?.cap ?? 0;
  const idle = wf?.idle_count ?? 0;
  const allocCmd =
    era === "era3"
      ? "allocate_era3_workforce"
      : era === "era2"
        ? "allocate_era2_workforce"
        : "allocate_workforce";
  const fillCmd =
    era === "era3"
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

  return (
    <div className="inplace-wf-bar tabular">
      {masterName && (
        <span className="hmi-master-badge" title="大师/帮工 0 人力占用">
          <StarIcon size={11} />
          {masterName}（0占）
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
        onClick={() => void dispatch({ cmd: allocCmd, node_id: nodeId, delta: -1 })}
      >
        -
      </button>
      <button
        type="button"
        className="btn-tiny pressable"
        disabled={idle <= 0 || (cap > 0 && allocated >= cap)}
        title={idle <= 0 ? "无空闲人力，请点击顶栏扩建居所/宿舍" : "增派 1 人"}
        onClick={() => void dispatch({ cmd: allocCmd, node_id: nodeId, delta: 1 })}
      >
        +
      </button>
      <button
        type="button"
        className="btn-tiny pressable"
        disabled={idle <= 0 || (cap > 0 && allocated >= cap)}
        onClick={() => void dispatch({ cmd: fillCmd, node_id: nodeId })}
      >
        满编
      </button>
    </div>
  );
}
