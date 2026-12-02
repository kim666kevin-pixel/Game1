export interface ToastState {
  text: string;
  ok: boolean;
}

export function GlobalToast({ toast }: { toast: ToastState | null }) {
  if (!toast) return null;
  return (
    <div className={toast.ok ? "global-toast" : "global-toast err"} role="status">
      {toast.text}
    </div>
  );
}

export function spawnFloatGain(text: string, clientX?: number, clientY?: number) {
  if (typeof document === "undefined") return;
  const el = document.createElement("div");
  el.className = "float-gain tabular";
  el.textContent = text;
  const x = clientX && clientX > 0 ? clientX : window.innerWidth - 110;
  const y = clientY && clientY > 0 ? clientY - 12 : window.innerHeight - 80;
  el.style.left = `${x}px`;
  el.style.top = `${y}px`;
  document.body.appendChild(el);
  window.setTimeout(() => el.remove(), 950);
}
