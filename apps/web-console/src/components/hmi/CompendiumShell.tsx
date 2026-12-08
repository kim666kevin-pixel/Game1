import type React from "react";
import type { GameCommand, HeirloomChroniclePanelDto } from "../../tauriBridge";
import { HeirloomChronicleView } from "./HeirloomChronicleView";

export interface CompendiumShellProps {
  subView: "compendium" | "heirloom";
  onChangeSubView: (next: "compendium" | "heirloom") => void;
  heirloomPanel?: HeirloomChroniclePanelDto | null;
  onRefreshHeirloom?: () => void;
  onCommand: (
    cmd: GameCommand | Record<string, unknown>,
    floatText?: string,
    evt?: React.MouseEvent,
  ) => Promise<unknown> | void;
  compendiumLabel?: string;
  readyHeirloomBadge?: string | null;
  children: React.ReactNode;
}

export function CompendiumShell({
  subView,
  onChangeSubView,
  heirloomPanel,
  onRefreshHeirloom,
  onCommand,
  compendiumLabel = "图鉴与终局大考",
  readyHeirloomBadge,
  children,
}: CompendiumShellProps) {
  return (
    <>
      <div className="l3-toolbar" style={{ marginBottom: 10 }}>
        <button
          type="button"
          className={`btn-plain ${subView === "compendium" ? "btn-active" : ""}`}
          onClick={() => onChangeSubView("compendium")}
        >
          {compendiumLabel}
        </button>
        <button
          type="button"
          className={`btn-plain ${subView === "heirloom" ? "btn-active" : ""}`}
          onClick={() => {
            onChangeSubView("heirloom");
            if (onRefreshHeirloom) onRefreshHeirloom();
          }}
        >
          传家宝与编年史{readyHeirloomBadge ? ` (${readyHeirloomBadge})` : ""}
        </button>
      </div>
      {subView === "heirloom" ? (
        <HeirloomChronicleView
          panel={heirloomPanel ?? null}
          onRefresh={onRefreshHeirloom ?? (() => {})}
          onCommand={onCommand}
        />
      ) : (
        children
      )}
    </>
  );
}
