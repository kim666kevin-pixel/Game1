import { useEffect, useLayoutEffect, useRef, useState } from "react";

export function HelpTip({ text }: { text: string }) {
  const [open, setOpen] = useState(false);
  const [shiftX, setShiftX] = useState(0);
  const wrapRef = useRef<HTMLSpanElement>(null);
  const popRef = useRef<HTMLSpanElement>(null);

  useEffect(() => {
    if (!open) return;
    const onDocClick = (e: MouseEvent) => {
      if (wrapRef.current && !wrapRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpen(false);
    };
    document.addEventListener("click", onDocClick);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("click", onDocClick);
      document.removeEventListener("keydown", onKey);
    };
  }, [open]);

  useLayoutEffect(() => {
    if (!open || !popRef.current) {
      setShiftX(0);
      return;
    }
    const rect = popRef.current.getBoundingClientRect();
    const pad = 12;
    let dx = 0;
    if (rect.left < pad) {
      dx = pad - rect.left;
    } else if (rect.right > window.innerWidth - pad) {
      dx = window.innerWidth - pad - rect.right;
    }
    if (dx !== 0) {
      setShiftX(dx);
    }
  }, [open]);

  const splitIdx = text.indexOf("。");
  const hasSplit = splitIdx > 0 && splitIdx < text.length - 1;
  const lead = hasSplit ? text.slice(0, splitIdx + 1) : text;
  const detail = hasSplit ? text.slice(splitIdx + 1).trim() : "";

  return (
    <span ref={wrapRef} className={`help-tip-wrap ${open ? "open" : ""}`}>
      <button
        type="button"
        className="help-tip-btn"
        aria-label="规则说明"
        aria-expanded={open}
        onClick={(e) => {
          e.stopPropagation();
          setOpen((v) => !v);
        }}
      >
        ?
      </button>
      <span
        ref={popRef}
        className="help-tip-pop"
        role="tooltip"
        style={shiftX !== 0 ? { transform: `translateX(calc(-50% + ${shiftX}px))` } : undefined}
      >
        <strong style={{ display: "block", marginBottom: detail ? 3 : 0 }}>{lead}</strong>
        {detail && <span style={{ opacity: 0.88 }}>{detail}</span>}
      </span>
    </span>
  );
}
