import { useMemo, useState } from "react";
import { FINISHES, finishByKey, swatchImage } from "./finishes";
import { api } from "../api";

/**
 * Pick a floor or wall finish from pictures. Finishes suited to the room type come first, but every
 * finish can be chosen. Groups (Laminate, Carpet, Ceramic tiles…) can be opened one at a time.
 */
export function FinishPicker({ surface, roomType, value, onPick }: {
  surface: "floor" | "wall"; roomType: string; value: string; onPick: (key: string) => void;
}) {
  const groups = useMemo(() => {
    // Real wall panels are placed as sheets on the walls chosen (Real products → the panel), not
    // spread over every wall as a finish.
    const list = FINISHES.filter((f) => (f.surface === surface || f.also?.includes(surface)) && !(surface === "wall" && f.group === "Wall panels: real products"));
    const names = Array.from(new Set(list.map((f) => f.group)));
    // Groups with something suggested for this room first.
    const score = (g: string) => (g.endsWith("real products") ? -1 : list.some((f) => f.group === g && f.suits?.includes(roomType)) ? 0 : 1);
    return names.sort((a, b) => score(a) - score(b)).map((g) => ({ name: g, items: list.filter((f) => f.group === g) }));
  }, [surface, roomType]);
  const current = finishByKey.get(value);
  const [open, setOpen] = useState<string>(current?.group ?? groups[0]?.name ?? "");
  return (
    <div className="finish-picker">
      <p className="small"><span className="muted">Now:</span> <strong>{current?.name ?? value}</strong>
        {current?.product && <><br /><span className="muted">{current.product.retailer} · code {current.product.code} · {current.product.size}{current.product.pricePence ? ` · £${(current.product.pricePence / 100).toFixed(2)}` : ""} · pattern drawn from its size and colour</span>{" "}
          <button className="link small" onClick={() => api.openUrl(current.product!.url).catch(() => undefined)}>View product</button></>}
      </p>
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
            <span>{f.name}{f.product && <small className="muted"> · {f.product.retailer}</small>}</span>
          </button>
        ))}
      </div>
    </div>
  );
}
