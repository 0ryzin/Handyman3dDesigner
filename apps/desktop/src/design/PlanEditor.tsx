import { type PointerEvent as RPointerEvent, useEffect, useMemo, useRef, useState } from "react";
import { Edit, ItemView, RoomView } from "../api";
import { mmText } from "./units";
import type { OpeningDrag, Picked } from "./Viewport3D";
import { footprintDepth, frame, snapItem, Snap } from "./products";

type P = [number, number];
const sub = (a: P, b: P): P => [a[0] - b[0], a[1] - b[1]];
const add = (a: P, b: P, k = 1): P => [a[0] + b[0] * k, a[1] + b[1] * k];
const len = (a: P) => Math.hypot(a[0], a[1]);
const unit = (a: P): P => { const l = len(a) || 1; return [a[0] / l, a[1] / l]; };
const dot = (a: P, b: P) => a[0] * b[0] + a[1] * b[1];
const label = (i: number) => String.fromCharCode(65 + (i % 26)) + (i >= 26 ? String(Math.floor(i / 26)) : "");

/** New position of each old wall after the corner list changed: a wall keeps its index while its start corner survives. */
function wallMap(oldN: number, survivors: (number | null)[]): (number | null)[] {
  return Array.from({ length: oldN }, (_, j) => survivors[j]);
}

/**
 * Changes wall `i` to length `L` by sliding the corners after it along the wall, as far as the next
 * wall running the opposite way (which takes up the difference), so every angle stays as it was.
 * If no wall runs the opposite way, only the wall's end corner moves.
 */
export function setWallLength(pts: P[], i: number, L: number): P[] {
  const n = pts.length;
  const u = unit(sub(pts[(i + 1) % n], pts[i]));
  const delta = L - len(sub(pts[(i + 1) % n], pts[i]));
  let run = 1;
  for (let k = 1; k < n; k++) {
    const w = (i + k) % n;
    const d = unit(sub(pts[(w + 1) % n], pts[w]));
    if (dot(d, u) < -0.9995) { run = k; break; }
  }
  return pts.map((p, j) => {
    const steps = (j - i + n) % n;
    return steps >= 1 && steps <= run ? add(p, u, delta) : p;
  });
}

/**
 * The 2D floor plan: select walls, doors, windows and products; type a wall's length; drag corners
 * (with typed X/Y); split a wall or remove a corner; slide doors and windows along their walls.
 * Every change goes through the same edits as the 3D view, so they share one undo history.
 */
export function PlanEditor({ room, items, selected, onSelect, apply, onDragOpening, onMoveItem }: {
  room: RoomView;
  items: ItemView[];
  selected: Picked;
  onSelect: (p: Picked) => void;
  apply: (edit: Edit, done?: string) => Promise<boolean> | unknown;
  onDragOpening: (label: string, change: OpeningDrag, done: boolean) => void;
  onMoveItem: (id: string, s: Snap) => void;
}) {
  const base: P[] = useMemo(() => room.walls.map((w) => w.start as P), [room]);
  const n = base.length;
  /** The view is turned so that the room doesn't spin when wall A changes direction. */
  const [rot, setRot] = useState(0);
  const [zoom, setZoom] = useState(1);
  const [pan, setPan] = useState<P>([0, 0]);
  const [live, setLive] = useState<P[] | null>(null);
  const [selCorner, setSelCorner] = useState<number | null>(null);
  const [typing, setTyping] = useState<number | null>(null);
  const [readout, setReadout] = useState<string | null>(null);
  const svg = useRef<SVGSVGElement>(null);
  const drag = useRef<null | { kind: "corner"; i: number; moved: boolean } | { kind: "pan"; at: P; pan0: P } | { kind: "opening"; label: string; wall: number; s0: number; t0: number; width: number; wl: number; last: number | null } | { kind: "item"; id: string; off: P; snap: Snap | null }>(null);
  const [ghost, setGhost] = useState<{ id: string; corners: P[] } | null>(null);
  const pts = live ?? base;
  useEffect(() => { if (selCorner != null && selCorner >= n) setSelCorner(null); }, [n, selCorner]);

  // World (mm, y up) <-> view (mm, y down, turned by rot).
  const [c, s] = [Math.cos(rot), Math.sin(rot)];
  const toV = (p: P): P => [p[0] * c - p[1] * s, -(p[0] * s + p[1] * c)];
  const toW = (v: P): P => { const x = v[0], y = -v[1]; return [x * c + y * s, -x * s + y * c]; };

  const thick = room.walls.map((w) => w.thicknessMm || 100);
  // Outward side of each wall, from the way round the corners go (so it follows a dragged corner).
  const area = pts.reduce((a, p, i) => a + p[0] * pts[(i + 1) % n][1] - pts[(i + 1) % n][0] * p[1], 0);
  const outs = pts.map((p, i) => {
    const d = unit(sub(pts[(i + 1) % n], p));
    return (area >= 0 ? [d[1], -d[0]] : [-d[1], d[0]]) as P;
  });
  /** Outside corner where the outer faces of wall i-1 and wall i meet (mitred). */
  const outer = pts.map((p, i) => {
    const j = (i + n - 1) % n;
    const [o1, o2] = [outs[j], outs[i]];
    const [t1, t2] = [thick[j], thick[i]];
    const d1 = unit(sub(p, pts[j])), d2 = unit(sub(pts[(i + 1) % n], p));
    const a1 = add(p, o1, t1), a2 = add(p, o2, t2);
    const den = d1[0] * d2[1] - d1[1] * d2[0];
    if (Math.abs(den) < 1e-6) return a2;
    const k = ((a2[0] - a1[0]) * d2[1] - (a2[1] - a1[1]) * d2[0]) / den;
    const q = add(a1, d1, k);
    return len(sub(q, p)) > 4 * Math.max(t1, t2) ? a2 : q;
  });
  // Fit the room (with room for the length labels), then zoom and pan.
  const vb = useMemo(() => {
    const vs = base.flatMap((p, i) => [toV(p), toV(add(p, outs[i] ?? [0, 0], (thick[i] ?? 100) + 600))]);
    const xs = vs.map((v) => v[0]), ys = vs.map((v) => v[1]);
    const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
    const size = Math.max(x1 - x0, y1 - y0, 2000) * 1.1;
    return { cx: (x0 + x1) / 2, cy: (y0 + y1) / 2, size };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [base, rot]);
  const size = vb.size / zoom;
  const viewBox = `${vb.cx + pan[0] - size / 2} ${vb.cy + pan[1] - size / 2} ${size} ${size}`;
  const px = size / 700; // about one screen pixel, in mm
  const at = (e: { clientX: number; clientY: number }): P => {
    const el = svg.current!;
    const pt = el.createSVGPoint();
    pt.x = e.clientX; pt.y = e.clientY;
    const r = pt.matrixTransform(el.getScreenCTM()!.inverse());
    return [r.x, r.y];
  };

  const commit = async (next: P[], map: (number | null)[] | null, done: string) => {
    const points = next.map((p) => [Math.round(p[0]), Math.round(p[1])] as P);
    const turn = Math.atan2(points[1][1] - points[0][1], points[1][0] - points[0][0]);
    const ok = await apply({ edit: "reshapeRoom", points, wallMap: map ?? [] }, done);
    setLive(null);
    if (ok !== false) setRot((r) => r + turn);
    return ok;
  };

  const snapCorner = (i: number, w: P): P => {
    // Round to 10 mm, then line up with the neighbouring corners as seen in the plan.
    const v = toV([Math.round(w[0] / 10) * 10, Math.round(w[1] / 10) * 10]);
    const tol = 10 * px;
    for (const j of [(i + n - 1) % n, (i + 1) % n]) {
      const q = toV(pts[j]);
      if (Math.abs(v[0] - q[0]) < tol) v[0] = q[0];
      if (Math.abs(v[1] - q[1]) < tol) v[1] = q[1];
    }
    return toW(v);
  };

  const onMove = (e: RPointerEvent) => {
    const d = drag.current;
    if (!d) return;
    if (d.kind === "pan") {
      const now = at(e);
      setPan([d.pan0[0] - (now[0] - d.at[0]), d.pan0[1] - (now[1] - d.at[1])]);
      return;
    }
    if (d.kind === "corner") {
      const p = snapCorner(d.i, toW(at(e)));
      const next = pts.map((q, j) => (j === d.i ? p : q));
      d.moved = true;
      setLive(next);
      const a = len(sub(next[d.i], next[(d.i + n - 1) % n])), b = len(sub(next[(d.i + 1) % n], next[d.i]));
      setReadout(`Wall ${label((d.i + n - 1) % n)}: ${mmText(Math.round(a))} · Wall ${label(d.i)}: ${mmText(Math.round(b))}`);
      return;
    }
    if (d.kind === "item") {
      const it = items.find((x) => x.id === d.id);
      if (!it) return;
      const w = toW(at(e));
      const sn = snapItem([w[0] + d.off[0], w[1] + d.off[1]], it.config, it.rotationDeg, room, items, it.id);
      d.snap = sn;
      setGhost({ id: it.id, corners: frame(sn.x, sn.y, sn.rot, it.config.widthMm, footprintDepth(it.config)).corners });
      setReadout(sn.wall ? `Against wall ${sn.wall}` : "Free-standing");
      return;
    }
    const w = toW(at(e));
    const st = pts[d.wall], u = unit(sub(pts[(d.wall + 1) % n], st));
    const t = dot(sub(w, st), u);
    const sNew = Math.round(Math.max(0, Math.min(d.wl - d.width, d.s0 + t - d.t0)));
    d.last = sNew;
    onDragOpening(d.label, { kind: "along", fromRightMm: sNew }, false);
    setReadout(`${mmText(Math.round(d.wl - sNew - d.width))} from the left corner · ${mmText(sNew)} from the right`);
  };
  const onUp = async () => {
    const d = drag.current;
    drag.current = null;
    setReadout(null);
    if (!d) return;
    if (d.kind === "corner") {
      if (d.moved && live) await commit(live, null, `Moved corner ${d.i + 1}`);
      else setLive(null);
    }
    if (d.kind === "opening" && d.last != null) onDragOpening(d.label, { kind: "along", fromRightMm: d.last }, true);
    if (d.kind === "item") {
      setGhost(null);
      if (d.snap) onMoveItem(d.id, d.snap);
    }
  };

  const split = (i: number) => {
    const mid: P = [(pts[i][0] + pts[(i + 1) % n][0]) / 2, (pts[i][1] + pts[(i + 1) % n][1]) / 2];
    const next = [...pts.slice(0, i + 1), mid, ...pts.slice(i + 1)];
    const survivors = pts.map((_, j) => (j <= i ? j : j + 1));
    void commit(next, wallMap(n, survivors), `Wall ${label(i)} split in two`).then(() => setSelCorner(i + 1));
  };
  const removeCorner = (k: number) => {
    if (n <= 3) return;
    const next = pts.filter((_, j) => j !== k);
    const survivors = pts.map((_, j) => (j === k ? null : j < k ? j : j - 1));
    void commit(next, wallMap(n, survivors), `Corner ${k + 1} removed`).then(() => setSelCorner(null));
  };
  const typedCorner = (k: number, x: number | null, y: number | null) => {
    // X and Y are measured from corner 1 along wall A and square to it.
    const o = pts[0], u = unit(sub(pts[1], pts[0])), v: P = [-u[1], u[0]];
    const cur = sub(pts[k], o);
    const [cx, cy] = [dot(cur, u), dot(cur, v)];
    const p = add(add(o, u, x ?? cx), v, y ?? cy);
    void commit(pts.map((q, j) => (j === k ? p : q)), null, `Corner ${k + 1} moved`);
  };

  const selWall = selected?.kind === "wall" ? selected.index : null;
  const selOpening = selected?.kind === "opening" ? selected.label : null;
  const selItem = selected?.kind === "item" ? selected.id : null;
  const poly = pts.map(toV).map((v) => v.join(",")).join(" ");
  const fs = 13 * px; // label size

  return (
    <div className="plan-editor">
      <svg ref={svg} viewBox={viewBox} className="plan-svg" role="img" aria-label="Floor plan"
        onPointerMove={onMove} onPointerUp={onUp} onPointerLeave={onUp}
        onPointerDown={(e) => { if (e.target === svg.current || (e.target as Element).classList.contains("plan-floor")) { drag.current = { kind: "pan", at: at(e), pan0: pan }; onSelect(null); setSelCorner(null); } }}
        onWheel={(e) => { const k = e.deltaY < 0 ? 1.15 : 1 / 1.15; setZoom((z) => Math.max(0.4, Math.min(8, z * k))); }}>
        <polygon className="plan-floor" points={poly} />
        {room.walls.map((w, i) => {
          const a = pts[i], b = pts[(i + 1) % n];
          const q = [a, b, outer[(i + 1) % n], outer[i]].map(toV).map((v) => v.join(",")).join(" ");
          return <polygon key={`w${i}`} points={q} className={`plan-wall ${selWall === i ? "sel" : ""}`}
            onPointerDown={(e) => { e.stopPropagation(); onSelect({ kind: "wall", index: i }); setSelCorner(null); }}><title>{`Wall ${w.label}`}</title></polygon>;
        })}
        {items.map((it) => (
          <g key={it.id} className="plan-item-g" onPointerDown={(e) => {
            e.stopPropagation();
            onSelect({ kind: "item", id: it.id });
            setSelCorner(null);
            const w = toW(at(e));
            drag.current = { kind: "item", id: it.id, off: [it.xMm - w[0], it.yMm - w[1]], snap: null };
          }}>
            <polygon className={`plan-item ${selItem === it.id ? "sel" : ""}`} points={it.corners.map((p) => toV(p as P).join(",")).join(" ")} />
            {(() => { const m = it.corners.reduce<P>((acc, p) => [acc[0] + p[0] / it.corners.length, acc[1] + p[1] / it.corners.length], [0, 0]); const v = toV(m);
              return <text x={v[0]} y={v[1]} className="plan-item-label" fontSize={fs * 0.85} textAnchor="middle" dominantBaseline="middle">{it.name.length > 22 ? it.name.slice(0, 20) + "…" : it.name}</text>; })()}
          </g>
        ))}
        {ghost && <polygon className="plan-item ghost" points={ghost.corners.map((p) => toV(p).join(",")).join(" ")} />}
        {room.openings.map((op) => {
          if (!op.span || op.wall >= n) return null;
          const a = pts[op.wall], u = unit(sub(pts[(op.wall + 1) % n], a)), o = outs[op.wall], t = thick[op.wall];
          const s0 = add(a, u, op.span[0]), s1 = add(a, u, op.span[1]);
          const gap = [s0, s1, add(s1, o, t), add(s0, o, t)].map(toV).map((v) => v.join(",")).join(" ");
          const door = op.kind === "door" || op.kind === "doubleDoor";
          const inward: P = op.swing === "out" ? o : [-o[0], -o[1]];
          const leafs: [P, P][] = op.kind === "doubleDoor" ? [[s0, u], [s1, [-u[0], -u[1]]]] : [[op.hinge === "left" ? s1 : s0, op.hinge === "left" ? [-u[0], -u[1]] : u]];
          const wdt = (op.span[1] - op.span[0]) / leafs.length;
          return (
            <g key={op.label} className={`plan-opening ${selOpening === op.label ? "sel" : ""}`}
              onPointerDown={(e) => {
                e.stopPropagation();
                onSelect({ kind: "opening", label: op.label });
                drag.current = { kind: "opening", label: op.label, wall: op.wall, s0: op.span![0], t0: dot(sub(toW(at(e)), a), u), width: op.span![1] - op.span![0], wl: room.walls[op.wall].lengthMm, last: null };
              }}>
              <polygon points={gap} className="plan-gap" />
              {door ? leafs.map(([h, dir], k) => {
                const tip = add(h, inward, wdt), end = add(h, dir, wdt);
                const [hv, tv, ev] = [toV(h), toV(tip), toV(end)];
                return <g key={k}><line x1={hv[0]} y1={hv[1]} x2={tv[0]} y2={tv[1]} className="plan-leaf" />
                  <path d={`M ${tv[0]} ${tv[1]} A ${wdt} ${wdt} 0 0 ${dot([dir[0], dir[1]], [inward[1], -inward[0]]) > 0 ? 1 : 0} ${ev[0]} ${ev[1]}`} className="plan-swing" /></g>;
              }) : (() => {
                const m0 = toV(add(s0, o, t / 2)), m1 = toV(add(s1, o, t / 2));
                return <line x1={m0[0]} y1={m0[1]} x2={m1[0]} y2={m1[1]} className="plan-glass" />;
              })()}
              {(() => { const m = toV(add(add(s0, u, (op.span[1] - op.span[0]) / 2), inward, 220)); return <text x={m[0]} y={m[1]} fontSize={fs * 0.85} textAnchor="middle" dominantBaseline="middle" className="plan-op-label">{op.label}</text>; })()}
            </g>
          );
        })}
        {room.walls.map((w, i) => {
          const a = pts[i], b = pts[(i + 1) % n];
          const L = Math.round(len(sub(b, a)));
          // Put the length label clear of the wall, whichever way the wall runs on screen.
          const ov = unit(sub(toV(outs[i]), toV([0, 0])));
          const clear = Math.abs(ov[0]) * 52 * px + Math.abs(ov[1]) * 15 * px + 10 * px;
          const m = toV(add(add(a, sub(b, a), 0.5), outs[i], thick[i] + clear));
          const lw = toV(add(add(a, sub(b, a), 0.5), outs[i], -230));
          return (
            <g key={`d${i}`}>
              <text x={lw[0]} y={lw[1]} fontSize={fs} textAnchor="middle" dominantBaseline="middle" className="plan-wall-label">{w.label}</text>
              {typing === i ? (
                <foreignObject x={m[0] - 70 * px} y={m[1] - 14 * px} width={140 * px} height={28 * px}>
                  <input className="plan-len-input" autoFocus defaultValue={String(L)} aria-label={`Length of wall ${w.label} in mm`}
                    style={{ fontSize: 13, width: "100%", height: "100%", boxSizing: "border-box" }}
                    onKeyDown={(e) => {
                      if (e.key === "Escape") setTyping(null);
                      if (e.key === "Enter") {
                        const v = Math.round(Number((e.target as HTMLInputElement).value.replace(/[^0-9.]/g, "")));
                        setTyping(null);
                        if (v >= 100 && v !== L) void commit(setWallLength(pts, i, v), null, `Wall ${w.label} is now ${mmText(v)}`);
                      }
                    }} onBlur={() => setTyping(null)} />
                </foreignObject>
              ) : (
                <g className="plan-len" onPointerDown={(e) => e.stopPropagation()} onClick={() => { onSelect({ kind: "wall", index: i }); setSelCorner(null); setTyping(i); }}>
                  <rect x={m[0] - 48 * px} y={m[1] - 11 * px} width={96 * px} height={22 * px} rx={4 * px} />
                  <text x={m[0]} y={m[1]} fontSize={fs} textAnchor="middle" dominantBaseline="middle">{mmText(L)}</text>
                  <title>Click to type a new length</title>
                </g>
              )}
            </g>
          );
        })}
        {pts.map((p, i) => {
          const v = toV(p);
          return <circle key={`c${i}`} cx={v[0]} cy={v[1]} r={(selCorner === i ? 9 : 7) * px} className={`plan-corner ${selCorner === i ? "sel" : ""}`}
            onPointerDown={(e) => { e.stopPropagation(); (e.target as Element).setPointerCapture?.(e.pointerId); setSelCorner(i); onSelect(null); drag.current = { kind: "corner", i, moved: false }; }}>
            <title>{`Corner ${i + 1}: drag to move`}</title></circle>;
        })}
      </svg>
      {readout && <div className="plan-readout">{readout}</div>}
      <div className="plan-tools">
        {selCorner != null && selCorner < n && (
          <CornerTools key={`${selCorner}-${pts[selCorner].join(",")}`} k={selCorner} pts={pts} canRemove={n > 3}
            onRemove={() => removeCorner(selCorner)} onTyped={(x, y) => typedCorner(selCorner, x, y)} />
        )}
        {selWall != null && selWall < n && selCorner == null && (
          <div className="plan-box">
            <strong>Wall {room.walls[selWall].label}</strong> {mmText(Math.round(len(sub(pts[(selWall + 1) % n], pts[selWall]))))}
            <div className="plan-actions">
              <button className="btn sm" onClick={() => setTyping(selWall)}>Type a length</button>
              <button className="btn sm" onClick={() => split(selWall)} disabled={n >= 40}>Split wall (add a corner)</button>
            </div>
          </div>
        )}
        {selWall == null && selCorner == null && !selOpening && !selItem && (
          <div className="plan-box muted small">Click a length to type it · drag a corner to move it · click a wall to split it · drag a door, window or product to move it · scroll to zoom, drag the floor to slide</div>
        )}
      </div>
    </div>
  );
}

function CornerTools({ k, pts, canRemove, onRemove, onTyped }: { k: number; pts: P[]; canRemove: boolean; onRemove: () => void; onTyped: (x: number | null, y: number | null) => void }) {
  const n = pts.length;
  const o = pts[0], u = unit(sub(pts[1], pts[0])), v: P = [-u[1], u[0]];
  const cur = sub(pts[k], o);
  const [x, y] = [Math.round(dot(cur, u)), Math.round(dot(cur, v))];
  const d1 = unit(sub(pts[k], pts[(k + n - 1) % n])), d2 = unit(sub(pts[(k + 1) % n], pts[k]));
  const area = pts.reduce((a, p, i) => a + p[0] * pts[(i + 1) % n][1] - pts[(i + 1) % n][0] * p[1], 0);
  const turn = Math.atan2(d1[0] * d2[1] - d1[1] * d2[0], dot(d1, d2)) * 180 / Math.PI;
  const angle = Math.round((180 - Math.sign(area || 1) * turn) * 10) / 10;
  const num = (s: string) => { const t = Number(s.replace(/[^0-9.-]/g, "")); return Number.isFinite(t) ? Math.round(t) : null; };
  return (
    <div className="plan-box">
      <strong>Corner {k + 1}</strong> <span className="muted small">inside angle {angle}°</span>
      {k === 0 ? <p className="small muted">Corner 1 is where the measurements start (X and Y are 0 here).</p> : (
        <div className="plan-xy">
          <label>X <input defaultValue={String(x)} onKeyDown={(e) => { if (e.key === "Enter") onTyped(num((e.target as HTMLInputElement).value), null); }} /> mm</label>
          <label>Y <input defaultValue={String(y)} onKeyDown={(e) => { if (e.key === "Enter") onTyped(null, num((e.target as HTMLInputElement).value)); }} /> mm</label>
          <p className="small muted">Measured from corner 1: X along wall A, Y square to it. Press Enter to apply.</p>
        </div>
      )}
      <div className="plan-actions">
        <button className="btn sm" onClick={onRemove} disabled={!canRemove}>Remove corner</button>
      </div>
    </div>
  );
}
