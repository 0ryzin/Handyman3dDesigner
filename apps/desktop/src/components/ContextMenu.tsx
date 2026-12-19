import { useEffect, useRef } from "react";

export interface MenuItem { label: string; danger?: boolean; onClick: () => void }

export function ContextMenu({ x, y, items, onClose }: { x: number; y: number; items: MenuItem[]; onClose: () => void }) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const down = (e: MouseEvent) => { if (!ref.current?.contains(e.target as Node)) onClose(); };
    const key = (e: KeyboardEvent) => { if (e.key === "Escape") onClose(); };
    window.addEventListener("mousedown", down);
    window.addEventListener("keydown", key);
    window.addEventListener("blur", onClose);
    window.addEventListener("resize", onClose);
    return () => {
      window.removeEventListener("mousedown", down);
      window.removeEventListener("keydown", key);
      window.removeEventListener("blur", onClose);
      window.removeEventListener("resize", onClose);
    };
  }, [onClose]);
  const left = Math.max(8, Math.min(x, window.innerWidth - 188));
  const top = Math.max(8, Math.min(y, window.innerHeight - items.length * 40 - 16));
  return (
    <div ref={ref} className="ctx-menu" style={{ left, top }} role="menu">
      {items.map((i) => (
        <button key={i.label} role="menuitem" className={i.danger ? "danger" : ""}
          onClick={() => { onClose(); i.onClick(); }}>{i.label}</button>
      ))}
    </div>
  );
}
