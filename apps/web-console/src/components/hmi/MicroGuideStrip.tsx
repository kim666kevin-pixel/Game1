import { useEffect, useMemo, useState } from "react";

export interface MicroGuideStep {
  label: string;
  done: boolean;
}

interface MicroGuideStripProps {
  guideKey: string;
  title?: string;
  steps: MicroGuideStep[];
}

export function MicroGuideStrip({ guideKey, title = "上手微引导", steps }: MicroGuideStripProps) {
  const storageKey = `game1_guide_dismissed_${guideKey}`;
  const allDone = useMemo(() => steps.length > 0 && steps.every((s) => s.done), [steps]);
  const [hidden, setHidden] = useState<boolean>(() => {
    try {
      if (localStorage.getItem(storageKey) === "1") return true;
    } catch {
      // ignore storage errors
    }
    return allDone;
  });

  useEffect(() => {
    try {
      if (localStorage.getItem(storageKey) === "1") {
        setHidden(true);
        return;
      }
    } catch {
      // ignore
    }
    if (!allDone) {
      setHidden(false);
      return;
    }
    if (!hidden) {
      const timer = window.setTimeout(() => {
        setHidden(true);
        try {
          localStorage.setItem(storageKey, "1");
        } catch {
          // ignore
        }
      }, 1800);
      return () => window.clearTimeout(timer);
    }
  }, [allDone, hidden, storageKey]);

  if (hidden) return null;

  return (
    <div className={`micro-guide-strip ${allDone ? "done" : ""}`}>
      <span className="micro-guide-title">{allDone ? "✓ 已掌握" : title}：</span>
      <div className="micro-guide-steps">
        {steps.map((s, idx) => (
          <span key={s.label} className={`micro-guide-step ${s.done ? "done" : ""}`}>
            {s.done ? "✓" : `${idx + 1}.`} {s.label}
          </span>
        ))}
      </div>
      <button
        type="button"
        className="btn-tiny"
        style={{ marginLeft: "auto", padding: "1px 6px", fontSize: 10 }}
        title="不再显示此引导"
        onClick={() => {
          setHidden(true);
          try {
            localStorage.setItem(storageKey, "1");
          } catch {
            // ignore
          }
        }}
      >
        ×
      </button>
    </div>
  );
}
