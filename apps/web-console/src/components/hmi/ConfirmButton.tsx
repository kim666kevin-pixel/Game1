import { useEffect, useRef, useState } from "react";
import type React from "react";

export interface ConfirmButtonProps {
  children: React.ReactNode;
  onConfirm: (e: React.MouseEvent<HTMLButtonElement>) => void | Promise<unknown>;
  confirmText?: string;
  timeoutMs?: number;
  className?: string;
  disabled?: boolean;
  title?: string;
  style?: React.CSSProperties;
}

export function ConfirmButton({
  children,
  onConfirm,
  confirmText = "再次点击确认？",
  timeoutMs = 3000,
  className = "btn-secondary",
  disabled = false,
  title,
  style,
}: ConfirmButtonProps) {
  const [armed, setArmed] = useState(false);
  const timerRef = useRef<number | null>(null);

  useEffect(() => {
    if (disabled && armed) {
      setArmed(false);
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
        timerRef.current = null;
      }
    }
  }, [disabled, armed]);

  useEffect(() => {
    return () => {
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
      }
    };
  }, []);

  const handleClick = (e: React.MouseEvent<HTMLButtonElement>) => {
    if (disabled) return;
    if (!armed) {
      setArmed(true);
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
      }
      timerRef.current = window.setTimeout(() => {
        setArmed(false);
        timerRef.current = null;
      }, timeoutMs);
      return;
    }
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
      timerRef.current = null;
    }
    setArmed(false);
    void onConfirm(e);
  };

  const armedStyle: React.CSSProperties | undefined = armed
    ? {
        ...style,
        background: "var(--rose-600)",
        borderColor: "var(--rose-600)",
        color: "#ffffff",
        fontWeight: 600,
      }
    : style;

  return (
    <button
      type="button"
      className={`${className} pressable`}
      disabled={disabled}
      title={armed ? "3 秒内再次点击以确认不可逆操作" : title}
      style={armedStyle}
      onClick={handleClick}
    >
      {armed ? confirmText : children}
    </button>
  );
}
