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

export function MicroGuideStrip({ guideKey: _guideKey, title = "上手微引导", steps }: MicroGuideStripProps) {
  const allDone = useMemo(() => steps.length > 0 && steps.every((s) => s.done), [steps]);
  const [hidden, setHidden] = useState<boolean>(() => allDone);

  useEffect(() => {
    if (!allDone) {
      setHidden(false);
      return;
    }
    if (!hidden) {
      const timer = window.setTimeout(() => setHidden(true), 1800);
      return () => window.clearTimeout(timer);
    }
  }, [allDone, hidden]);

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
    </div>
  );
}
