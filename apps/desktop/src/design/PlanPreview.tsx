import { ItemView, RoomView } from "../api";
import { mmText } from "./units";

type P = [number, number];

const add = (a: P, b: P, k = 1): P => [a[0] + b[0] * k, a[1] + b[1] * k];
const lerp = (a: P, b: P, t: number): P => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];

/**
 * A simple top-down drawing of the room: floor, walls with their letters and lengths, doors and windows.
 * Plan coordinates are millimetres with y pointing up; the drawing flips y so the front wall (A) is at the bottom.
 */
export function PlanPreview({ room, items = [], selectedWall, onWallClick, selectedOpening, height = 260, showLengths = true }: {
  room: RoomView;
  items?: ItemView[];
  selectedWall?: number | null;
  onWallClick?: (index: number) => void;
  selectedOpening?: string | null;
  height?: number;
  showLengths?: boolean;
}) {
  const walls = room.walls.map((w, i) => {
    const dx = w.end[0] - w.start[0];
    const dy = w.end[1] - w.start[1];
    const len = Math.hypot(dx, dy) || 1;
    const out: P = w.outward[0] === 0 && w.outward[1] === 0 ? [dy / len, -dx / len] : w.outward;
    const t = w.thicknessMm || 100;
    return { w, i, out, t, u: [dx / len, dy / len] as P };
  });
  const pts: P[] = walls.flatMap(({ w, out, t }) => [w.start, w.end, add(w.start, out, t), add(w.end, out, t)]);
  if (pts.length === 0) return null;
  const xs = pts.map((p) => p[0]);
  const ys = pts.map((p) => p[1]);
  const extent = Math.max(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys), 1000);
  const pad = extent * (showLengths ? 0.16 : 0.06);
  const minX = Math.min(...xs) - pad;
  const maxY = Math.max(...ys) + pad;
  const w = Math.max(...xs) - Math.min(...xs) + pad * 2;
  const h = Math.max(...ys) - Math.min(...ys) + pad * 2;
  const fy = (y: number) => maxY - y; // flip so +y is up
  const pt = (p: P) => `${p[0] - minX},${fy(p[1])}`;
  const font = extent / 26;

  return (
    <svg className="plan-preview" viewBox={`0 0 ${w} ${h}`} style={{ height }} role="img"
      aria-label={`Plan of the room, ${room.walls.length} walls`}>
      <polygon points={room.corners.map(pt).join(" ")} className="pp-floor" />
      {walls.map(({ w: wall, i, out, t }) => {
        const band = [wall.start, wall.end, add(wall.end, out, t), add(wall.start, out, t)];
        const sel = selectedWall === i;
        return (
          <g key={`w${i}`} className={`pp-wall ${sel ? "sel" : ""} ${onWallClick ? "clickable" : ""}`}
            onClick={onWallClick ? () => onWallClick(i) : undefined}>
            <polygon points={band.map(pt).join(" ")} />
            {/* a wider invisible target so thin walls are easy to click */}
            {onWallClick && <line className="pp-hit" x1={wall.start[0] - minX} y1={fy(wall.start[1])} x2={wall.end[0] - minX} y2={fy(wall.end[1])} strokeWidth={font * 2.2} />}
          </g>
        );
      })}
      {items.map((it) => (
        <g key={it.id} className={`pp-item ${it.config.kind === "wallCabinet" ? "wall-unit" : ""} ${it.problem ? "bad" : ""}`}>
          <polygon points={it.corners.map(pt).join(" ")} />
          {/* the front edge */}
          <line x1={it.corners[2][0] - minX} y1={fy(it.corners[2][1])} x2={it.corners[3][0] - minX} y2={fy(it.corners[3][1])} className="pp-item-front" />
        </g>
      ))}
      {room.openings.map((o) => {
        const ww = walls[o.wall];
        if (!ww || !o.span) return null;
        const a = add(ww.w.start, ww.u, o.span[0]);
        const b = add(ww.w.start, ww.u, o.span[1]);
        const gap = [a, b, add(b, ww.out, ww.t), add(a, ww.out, ww.t)];
        const isDoor = o.kind === "door" || o.kind === "doubleDoor";
        const isWin = o.kind === "window" || o.kind === "fixedWindow";
        const inward: P = [-ww.out[0], -ww.out[1]];
        const width = o.span[1] - o.span[0];
        const sel = selectedOpening === o.label;
        // Single door: leaf drawn open at 90° from its hinge, with the swing arc. Hinge "left" as seen
        // from inside facing the wall = the end nearer the wall's end corner.
        const hinge = o.hinge === "left" ? b : a;
        const free = o.hinge === "left" ? a : b;
        const leafEnd = add(hinge, inward, width);
        return (
          <g key={o.label} className={`pp-opening ${sel ? "sel" : ""} ${o.problem ? "bad" : ""}`}>
            <polygon className="pp-gap" points={gap.map(pt).join(" ")} />
            {isWin && <line className="pp-glass" x1={lerp(a, add(a, ww.out, ww.t), 0.5)[0] - minX} y1={fy(lerp(a, add(a, ww.out, ww.t), 0.5)[1])}
              x2={lerp(b, add(b, ww.out, ww.t), 0.5)[0] - minX} y2={fy(lerp(b, add(b, ww.out, ww.t), 0.5)[1])} />}
            {isDoor && o.kind === "door" && (
              <>
                <line className="pp-leaf" x1={hinge[0] - minX} y1={fy(hinge[1])} x2={leafEnd[0] - minX} y2={fy(leafEnd[1])} />
                <path className="pp-swing" d={`M ${leafEnd[0] - minX} ${fy(leafEnd[1])} A ${width} ${width} 0 0 ${o.hinge === "left" ? 1 : 0} ${free[0] - minX} ${fy(free[1])}`} />
              </>
            )}
            {o.kind === "doubleDoor" && (() => {
              const half = width / 2;
              const l1 = add(a, inward, half);
              const l2 = add(b, inward, half);
              const mid = lerp(a, b, 0.5);
              return (
                <>
                  <line className="pp-leaf" x1={a[0] - minX} y1={fy(a[1])} x2={l1[0] - minX} y2={fy(l1[1])} />
                  <line className="pp-leaf" x1={b[0] - minX} y1={fy(b[1])} x2={l2[0] - minX} y2={fy(l2[1])} />
                  <path className="pp-swing" d={`M ${l1[0] - minX} ${fy(l1[1])} A ${half} ${half} 0 0 0 ${mid[0] - minX} ${fy(mid[1])}`} />
                  <path className="pp-swing" d={`M ${l2[0] - minX} ${fy(l2[1])} A ${half} ${half} 0 0 1 ${mid[0] - minX} ${fy(mid[1])}`} />
                </>
              );
            })()}
            <text className="pp-olabel" x={lerp(a, b, 0.5)[0] + inward[0] * font * 1.6 - minX} y={fy(lerp(a, b, 0.5)[1] + inward[1] * font * 1.6)}
              fontSize={font * 0.8} textAnchor="middle" dominantBaseline="middle">{o.label}</text>
          </g>
        );
      })}
      {walls.map(({ w: wall, i, out, t }) => {
        const mid = lerp(wall.start, wall.end, 0.5);
        const inside = add(mid, out, -font * 1.5);
        const outside = add(mid, out, t + font * 1.4);
        const sel = selectedWall === i;
        // Lengths run along their wall, turned so they never read upside down.
        let ang = (Math.atan2(-(wall.end[1] - wall.start[1]), wall.end[0] - wall.start[0]) * 180) / Math.PI;
        if (ang > 90) ang -= 180;
        if (ang <= -90) ang += 180;
        const ox = outside[0] - minX;
        const oy = fy(outside[1]);
        return (
          <g key={`l${i}`} className="pp-labels" onClick={onWallClick ? () => onWallClick(i) : undefined}>
            <circle cx={inside[0] - minX} cy={fy(inside[1])} r={font * 0.85} className={`pp-badge ${sel ? "sel" : ""}`} />
            <text x={inside[0] - minX} y={fy(inside[1])} fontSize={font} textAnchor="middle" dominantBaseline="central" className="pp-letter">{wall.label}</text>
            {showLengths && (
              <text x={ox} y={oy} transform={`rotate(${ang.toFixed(1)} ${ox} ${oy})`} fontSize={font * 0.85} textAnchor="middle" dominantBaseline="central" className="pp-len">
                {mmText(wall.lengthMm)}
              </text>
            )}
          </g>
        );
      })}
    </svg>
  );
}
