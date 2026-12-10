import { useMemo, useState } from "react";
import { FINISHES, finishByKey, swatchImage } from "./finishes";

/**
 * Pick a floor or wall finish from pictures. Finishes suited to the room type come first, but every
 * finish can be chosen. Groups (Laminate, Carpet, Ceramic tiles…) can be opened one at a time.
 */
export function FinishPicker({ surface, roomType, value, onPick }: {
  surface: "floor" | "wall"; roomType: string; value: string; onPick: (key: string) => void;
}) {
  const groups = useMemo(() => {
    const list = FINISHES.filter((f) => f.surface === surface);
    const names = Array.from(new Set(list.map((f) => f.group)));
    // Groups with something suggested for this room first.
    const score = (g: string) => (list.some((f) => f.group === g && f.suits?.includes(roomType)) ? 0 : 1);
    return names.sort((a, b) => score(a) - score(b)).map((g) => ({ name: g, items: list.filter((f) => f.group === g) }));
  }, [surface, roomType]);
  const current = finishByKey.get(value);
  const [open, setOpen] = useState<string>(current?.group ?? groups[0]?.name ?? "");
  return (
    <div className="finish-picker">
      <p className="small"><span className="muted">Now:</span> <strong>{current?.name ?? value}</strong></p>
      <div className="fp-groups" role="tablist">
        {groups.map((g) => (
          <button key={g.name} role="tab" aria-selected={open === g.name} className={open === g.name ? "on" : ""} onClick={() => setOpen(g.name)}>{g.name}</button>
        ))}
      </div>
      <div className="fp-items">
        {groups.find((g) => g.name === open)?.items.map((f) => (
          <button key={f.key} className={`fp-item ${value === f.key ? "on" : ""}`} title={f.name} aria-pressed={value === f.key}
            onClick={() => value !== f.key && onPick(f.key)}>
            <img src={swatchImage(f.key) ?? undefined} alt="" />
            <span>{f.name}</span>
          </button>
        ))}
      </div>
    </div>
  );
}
