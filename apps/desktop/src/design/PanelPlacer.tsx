import { useMemo, useState } from "react";
import { DesignView, Edit, ItemView, LibraryProduct, PanelArea, RoomView } from "../api";
import { productFinishKey } from "./finishes";
import { LengthInput, mmText } from "./units";

/** Where an item's footprint lies against each wall it stands against: [wall, from, to] (mm along the wall). */
export function spansAgainstWalls(room: RoomView, it: ItemView): [number, number, number][] {
  const out: [number, number, number][] = [];
  for (const w of room.walls) {
    const dx = w.end[0] - w.start[0], dy = w.end[1] - w.start[1];
    const len = Math.hypot(dx, dy) || 1;
    const u = [dx / len, dy / len];
    // Distance from the wall's inside face into the room, and position along it, of each corner.
    const pts = it.corners.map(([x, y]) => {
      const rx = x - w.start[0], ry = y - w.start[1];
      return { along: rx * u[0] + ry * u[1], into: -(rx * w.outward[0] + ry * w.outward[1]) };
    });
    const touching = pts.filter((p) => Math.abs(p.into) < 30);
    if (touching.length < 2) continue;
    const a = Math.max(0, Math.min(...touching.map((p) => p.along)));
    const b = Math.min(len, Math.max(...touching.map((p) => p.along)));
    if (b - a > 100) out.push([w.index, Math.round(a), Math.round(b)]);
  }
  return out;
}

const SHOWERY = ["showerTray", "bath", "showerBath"];

/**
 * Placing a wall panel product: on one wall (all of it or part of it, up to a height), or round a
 * shower tray or bath on the walls it stands against. Nothing is put on other walls.
 */
export function PanelPlacer({ product, view, apply, onDone }: {
  product: LibraryProduct;
  view: DesignView;
  apply: (e: Edit, done?: string) => Promise<boolean>;
  onDone: () => void;
}) {
  const room = view.room as RoomView;
  const key = productFinishKey(product.shopKey);
  const sheetH = Math.max(product.widthMm, product.heightMm, product.depthMm) || 2400;
  const [wall, setWall] = useState(0);
  const w = room.walls[wall];
  const [from, setFrom] = useState<number | null>(0);
  const [to, setTo] = useState<number | null>(null);
  const [bottom, setBottom] = useState<number | null>(0);
  const [top, setTop] = useState<number | null>(Math.min(room.ceilingMm, sheetH));
  const end = to ?? Math.round(w?.lengthMm ?? 0);
  const around = useMemo(() => view.items.filter((it) => SHOWERY.includes(it.config.kind)).map((it) => ({ it, spans: spansAgainstWalls(room, it) })).filter((x) => x.spans.length > 0), [view, room]);
  const placed = (room.panelAreas ?? []).filter((a) => a.key === key);
  const area = (wallIx: number, a: number, b: number, lo: number, hi: number): PanelArea => ({ id: "", wall: wallIx, key, fromMm: a, toMm: b, bottomMm: lo, topMm: hi });
  const label = (i: number) => room.walls[i]?.label ?? "?";

  async function placeAround(spans: [number, number, number][], name: string) {
    let ok = true;
    const hi = Math.min(room.ceilingMm, sheetH, 2100);
    for (const [ix, a, b] of spans) ok = (await apply({ edit: "setPanels", area: area(ix, a, b, 0, hi) }, `${product.name}: wall ${label(ix)}`)) && ok;
    if (ok) onDone();
    void name;
  }

  return (
    <div className="form">
      <p className="small muted">{product.retailer} · code {product.code} · sheets {product.widthMm} × {Math.max(product.heightMm, product.depthMm)} mm. The panels go only where you put them: other walls are left as they are.</p>
      {around.length > 0 && <>
        <h4>Round a shower or bath</h4>
        <div className="wbw-actions">
          {around.map(({ it, spans }) => (
            <button key={it.id} className="btn" onClick={() => placeAround(spans, it.name)}>
              {it.name} {it.id}: wall{spans.length > 1 ? "s" : ""} {spans.map((s) => label(s[0])).join(" and ")}, up to {mmText(Math.min(room.ceilingMm, sheetH, 2100))}
            </button>
          ))}
        </div>
      </>}
      <h4>On one wall</h4>
      <label className="field">Wall
        <select value={wall} onChange={(e) => { setWall(Number(e.target.value)); setTo(null); setFrom(0); }}>
          {room.walls.map((x) => <option key={x.index} value={x.index}>Wall {x.label} ({mmText(x.lengthMm)})</option>)}
        </select>
      </label>
      <div className="row">
        <LengthInput label="From (along the wall)" value={from} onCommit={setFrom} />
        <LengthInput label="To" value={end} onCommit={setTo} />
      </div>
      <div className="row">
        <LengthInput label="From the floor" value={bottom} onCommit={setBottom} />
        <LengthInput label="Up to" value={top} onCommit={setTop} />
      </div>
      <p className="muted small">Along the wall is measured from its start corner, as seen from inside the room.</p>
      <div className="wbw-actions">
        <button className="btn primary" disabled={from == null || bottom == null || top == null}
          onClick={async () => { if (await apply({ edit: "setPanels", area: area(wall, from ?? 0, end, bottom ?? 0, top ?? 0) }, `${product.name} on wall ${w.label}`)) onDone(); }}>
          Put panels here
        </button>
        <button className="btn" onClick={async () => { if (await apply({ edit: "setPanels", area: area(wall, 0, Math.round(w.lengthMm), 0, Math.min(room.ceilingMm, sheetH)) }, `${product.name} on wall ${w.label}`)) onDone(); }}>
          The whole of wall {w?.label}
        </button>
      </div>
      {placed.length > 0 && <>
        <h4>Already placed</h4>
        <ul className="plain">
          {placed.map((a) => (
            <li key={a.id}>
              Wall {label(a.wall)}: {mmText(a.fromMm)} to {mmText(a.toMm)} along, {mmText(a.bottomMm)} to {mmText(a.topMm)} high{" "}
              <button className="btn sm" onClick={() => apply({ edit: "removePanels", id: a.id }, "Panels removed. You can undo this.")}>Remove</button>
            </li>
          ))}
        </ul>
      </>}
    </div>
  );
}
