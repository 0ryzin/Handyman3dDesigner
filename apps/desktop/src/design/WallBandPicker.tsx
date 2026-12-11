import { useState } from "react";
import { Edit, WallBand } from "../api";
import { FinishPicker } from "./FinishPicker";
import { finishByKey } from "./finishes";
import { LengthInput, mmText } from "./units";

/** Common band heights; any height between 100 mm and just under the ceiling can be typed. */
const HEIGHTS: { mm: number; name: string }[] = [
  { mm: 900, name: "Dado (900 mm)" },
  { mm: 1200, name: "Half height (1200 mm)" },
  { mm: 2000, name: "Shower height (2000 mm)" },
];

/**
 * A band of tiles, panelling or a second paint colour on the lower part of the walls, with the
 * wall's own finish above. Used for all walls (target "walls") or one wall ("wall:<index>").
 */
export function WallBandPicker({ target, band, ceilingMm, roomType, apply, label }: {
  target: string; band: WallBand | null; ceilingMm: number; roomType: string;
  apply: (edit: Edit, done?: string) => unknown; label: string;
}) {
  const [open, setOpen] = useState(false);
  const [height, setHeight] = useState(band?.heightMm ?? (roomType === "bathroom" ? 1200 : 900));
  const set = (key: string, h: number) => apply({ edit: "setWallBand", target, key, heightMm: h }, key ? `${label}: tiled band` : `${label}: band taken off`);
  const name = band ? finishByKey.get(band.key)?.name ?? band.key : null;
  if (!band && !open) {
    return (
      <div className="band-picker">
        <p className="small muted">No band. A band covers the wall from the floor up to a height (tiles, panelling or a second colour), with the wall finish above.</p>
        <button className="btn sm" onClick={() => setOpen(true)}>Add a band…</button>
      </div>
    );
  }
  const max = ceilingMm - 1;
  const heightOk = height >= 100 && height <= max;
  return (
    <div className="band-picker">
      {band && <p className="small"><span className="muted">Band now:</span> <strong>{name}</strong>, up to {mmText(band.heightMm)}</p>}
      <div className="band-heights">
        {HEIGHTS.filter((h) => h.mm < ceilingMm).map((h) => (
          <button key={h.mm} className={`btn sm ${height === h.mm ? "on" : ""}`} aria-pressed={height === h.mm}
            onClick={() => { setHeight(h.mm); if (band) set(band.key, h.mm); }}>{h.name}</button>
        ))}
      </div>
      <LengthInput label="Band height" value={height} invalidText={`Between 100 mm and ${mmText(max)} (the ceiling is ${mmText(ceilingMm)})`}
        onCommit={(v) => { if (v) { setHeight(v); if (band && v >= 100 && v <= max) set(band.key, v); } }} />
      {!heightOk && <p className="notice small">The band must be between 100 mm and {mmText(max)} high. To cover the whole wall, choose the tile as the wall's finish instead.</p>}
      <p className="small muted">{band ? "Change what the band is made of:" : "Choose what the band is made of:"}</p>
      <FinishPicker surface="wall" roomType={roomType} value={band?.key ?? ""} onPick={(k) => { if (heightOk) set(k, height); }} />
      <div className="wbw-actions">
        {band && <button className="btn sm" onClick={() => { set("", 0); setOpen(false); }}>Take the band off</button>}
        {!band && <button className="link small" onClick={() => setOpen(false)}>Cancel</button>}
      </div>
    </div>
  );
}
