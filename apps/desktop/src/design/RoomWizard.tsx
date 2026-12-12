import { type ReactElement, useEffect, useMemo, useRef, useState } from "react";
import { designApi, DesignView, errorText, Outline, Project, RoomRecipe, RoomView, roomLabel } from "../api";
import { Icon } from "../components/Icon";
import { CEILING_DEFAULT, Layout, outlineFrom, READY_MADE, SIMPLE, WALL_DEFAULT } from "./layouts";
import { PlanPreview } from "./PlanPreview";
import { LengthInput, mmText } from "./units";

type Method = "simple" | "readyMade" | "walls" | "draw";

const METHODS: { id: Method; title: string; text: string; icon: string; soon?: boolean }[] = [
  { id: "simple", title: "Simple room", text: "A square or rectangular room. You only need the lengths of two walls.", icon: "10,25 90,25 90,80 10,80" },
  { id: "readyMade", title: "Ready-made layout", text: "Pick a common shape, such as an L-shaped room or a chimney breast, then type its measurements.", icon: "10,10 55,10 55,40 90,40 90,90 10,90" },
  { id: "walls", title: "Measure wall by wall", text: "Go round the room and type each wall's length and what each corner is like, the way you wrote them down on site.", icon: "12,30 48,12 88,26 80,84 22,78" },
  { id: "draw", title: "Draw it", text: "Click to mark the corners on a plan, then adjust the lengths.", icon: "15,80 15,20 60,20 85,55 60,80" },
];

function Tile({ points }: { points: string }) {
  return (
    <svg viewBox="0 0 100 100" className="shape-tile" aria-hidden="true">
      <polygon points={points} />
    </svg>
  );
}

/** Live check of a room as it is typed: the engine solves it and the plan is drawn. */
function useRoomPreview(recipe: RoomRecipe | null) {
  const [view, setView] = useState<RoomView | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const key = recipe ? JSON.stringify(recipe) : "";
  useEffect(() => {
    if (!recipe) { setView(null); setError(null); return; }
    let alive = true;
    setBusy(true);
    const t = setTimeout(() => {
      designApi.preview(recipe)
        .then((v) => { if (alive) { setView(v); setError(v.problem); } })
        .catch((e) => { if (alive) { setView(null); setError(errorText(e)); } })
        .finally(() => alive && setBusy(false));
    }, 250);
    return () => { alive = false; clearTimeout(t); };
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  return { view, error, busy };
}

/** Guided room creation. Ends by creating the room in the project. */
export function RoomWizard({ project, onCreated, onCancel }: {
  project: Project; onCreated: (v: DesignView) => void; onCancel?: () => void;
}) {
  const [method, setMethod] = useState<Method | null>(null);
  const [layout, setLayout] = useState<Layout | null>(null);
  const [values, setValues] = useState<Record<string, number | null>>({});
  const [walls, setWalls] = useState<WallRow[]>(() => Array.from({ length: 4 }, () => ({ length: null, corner: "square", other: 135 })));
  const [name, setName] = useState(roomLabel(project.roomType) === "Other" ? "Room" : roomLabel(project.roomType));
  const [ceiling, setCeiling] = useState<number | null>(CEILING_DEFAULT);
  const [thickness, setThickness] = useState<number | null>(WALL_DEFAULT);
  const [more, setMore] = useState(false);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  function pick(m: Method) {
    setMethod(m);
    setSaveError(null);
    if (m === "simple") chooseLayout(SIMPLE[0]);
    else if (m === "readyMade") setLayout(null);
  }
  function chooseLayout(l: Layout) {
    setLayout(l);
    setValues({ ...l.defaults });
  }

  const outline: Outline | null = useMemo(() => {
    if (method === "walls") {
      if (walls.some((w) => !w.length)) return null;
      return {
        kind: "walls",
        walls: walls.map((w) => ({
          lengthMm: w.length as number,
          cornerDeg: w.corner === "square" ? 90 : w.corner === "inward" ? 270 : w.other,
          cornerMeasured: w.corner !== "square",
        })),
      };
    }
    if (!layout || layout.fields.some((f) => !values[f.key])) return null;
    return outlineFrom(layout, values as Record<string, number>);
  }, [method, layout, values, walls]);

  const recipe: RoomRecipe | null = outline && ceiling && thickness
    ? { name: name.trim() || "Room", roomType: project.roomType, outline, ceilingMm: ceiling, wallThicknessMm: thickness }
    : null;
  const preview = useRoomPreview(recipe);

  async function create() {
    if (!recipe) return;
    setSaving(true);
    try { onCreated(await designApi.apply(project.id, { edit: "createRoom", recipe })); }
    catch (e) { setSaveError(errorText(e)); }
    finally { setSaving(false); }
  }

  if (!method) {
    return (
      <div className="wizard">
        <div className="wizard-head">
          <h2>How do you want to describe the room?</h2>
          <p className="muted">Pick whichever matches the measurements you took. You can change any measurement later.</p>
        </div>
        <div className="method-grid">
          {METHODS.map((m) => (
            <button key={m.id} className={`method-card ${m.soon ? "soon" : ""}`} disabled={m.soon}
              onClick={() => !m.soon && pick(m.id as Method)}>
              <Tile points={m.icon} />
              <strong>{m.title}</strong>
              <span className="muted small">{m.text}</span>
              {m.soon && <span className="tag">Coming in the next build</span>}
            </button>
          ))}
        </div>
        {onCancel && <div className="wizard-foot"><button className="btn" onClick={onCancel}>Cancel</button></div>}
      </div>
    );
  }

  const back = () => {
    if (method === "readyMade" && layout) { setLayout(null); return; }
    setMethod(null);
  };

  return (
    <div className="wizard">
      <div className="wizard-head">
        <button className="btn sm" onClick={back}><Icon name="back" size={16} /> Back</button>
        <h2>{method === "simple" ? "Simple room" : method === "readyMade" ? (layout ? layout.name : "Choose a layout") : method === "draw" ? "Draw the room" : "Measure wall by wall"}</h2>
      </div>

      {method === "draw" ? (
        <DrawPad onDone={(rows) => { setWalls(rows); setMethod("walls"); }} />
      ) :
      method === "readyMade" && !layout ? (
        <div className="method-grid">
          {READY_MADE.map((l) => (
            <button key={l.kind} className="method-card" onClick={() => chooseLayout(l)}>
              <Tile points={l.icon} />
              <strong>{l.name}</strong>
              <span className="muted small">{l.blurb}</span>
            </button>
          ))}
        </div>
      ) : (
        <div className="wizard-body">
          <div className="wizard-form">
            <label className="len-field">
              <span className="len-label">Room name</span>
              <input className="input" value={name} onChange={(e) => setName(e.target.value)} style={{ width: 220 }} />
            </label>
            {method === "simple" && <p className="muted small">Type the length of wall A and wall B. If they're the same, the room is square.</p>}
            {method !== "walls" && layout && layout.fields.map((f, i) => (
              <LengthInput key={`${layout.kind}-${f.key}`} label={f.label} hint={f.hint} value={values[f.key] ?? null} autoFocus={i === 0}
                onCommit={(v) => setValues((x) => ({ ...x, [f.key]: v }))} />
            ))}
            {method === "walls" && <WallByWall rows={walls} setRows={setWalls} />}
            <LengthInput label="Ceiling height" hint="Usually about 2400 mm" value={ceiling} onCommit={setCeiling} />
            <button className="link small" onClick={() => setMore((m) => !m)}>{more ? "Fewer options" : "More options"}</button>
            {more && (
              <LengthInput label="Wall thickness" hint="Only changes how thick the walls look. 100 mm suits most rooms." value={thickness} onCommit={setThickness} />
            )}
          </div>
          <div className="wizard-preview">
            {preview.view ? (
              <>
                <PlanPreview room={preview.view} height={320} />
                <p className="muted small center">
                  Floor area {preview.view.areaM2.toFixed(2)} m² · walls round the room {mmText(preview.view.perimeterMm)}
                </p>
              </>
            ) : (
              <div className="preview-empty muted">
                {recipe ? (preview.busy ? "Checking…" : "") : "Fill in the measurements to see the room here."}
              </div>
            )}
            {preview.error && <p className="problem">{preview.error}</p>}
            {!preview.error && preview.view?.status === "unsure" && (
              <p className="notice">These measurements leave the shape a little uncertain. The room will be drawn, and you can add measurements later.</p>
            )}
          </div>
        </div>
      )}

      {(method !== "readyMade" || layout) && method !== "draw" && (
        <div className="wizard-foot">
          {saveError && <p className="problem">{saveError}</p>}
          <span className="spacer" />
          {onCancel && <button className="btn" onClick={onCancel}>Cancel</button>}
          <button className="btn primary" disabled={!recipe || !!preview.error || preview.busy || saving || !preview.view} onClick={create}>
            Create the room <Icon name="open" size={16} />
          </button>
        </div>
      )}
    </div>
  );
}

export interface WallRow { length: number | null; corner: "square" | "inward" | "other"; other: number }

const letter = (i: number) => String.fromCharCode(65 + (i % 26)) + (i >= 26 ? String(Math.floor(i / 26)) : "");

function WallByWall({ rows, setRows }: { rows: WallRow[]; setRows: (f: (r: WallRow[]) => WallRow[]) => void }) {
  const set = (i: number, patch: Partial<WallRow>) => setRows((r) => r.map((x, j) => (j === i ? { ...x, ...patch } : x)));
  const firstRef = useRef<HTMLDivElement>(null);
  return (
    <div className="wbw" ref={firstRef}>
      <p className="muted small">Start at any wall and walk round the room <strong>keeping the walls on your right</strong>. For each wall, type its length, then say what the corner at the end of it is like. The last corner joins back to the first wall.</p>
      <div className="wbw-rows">
        {rows.map((r, i) => (
          <div key={i} className="wbw-row">
            <span className="wbw-letter">{letter(i)}</span>
            <LengthInput value={r.length} onCommit={(v) => set(i, { length: v })} width={90} />
            <select className="input sm" value={r.corner} aria-label={`Corner after wall ${letter(i)}`}
              onChange={(e) => set(i, { corner: e.target.value as WallRow["corner"] })}>
              <option value="square">then a normal square corner</option>
              <option value="inward">then a corner that sticks into the room</option>
              <option value="other">then a corner at another angle</option>
            </select>
            {r.corner === "other" && (
              <span className="len-input"><input className="input" style={{ width: 64 }} inputMode="decimal" value={r.other}
                onChange={(e) => set(i, { other: Number(e.target.value) || 0 })} aria-label="Angle in degrees" /><span className="unit">°</span></span>
            )}
          </div>
        ))}
      </div>
      <div className="wbw-actions">
        <button className="btn sm" onClick={() => setRows((r) => [...r, { length: null, corner: "square", other: 135 }])}><Icon name="plus" size={14} /> Add a wall</button>
        <button className="btn sm" disabled={rows.length <= 3} onClick={() => setRows((r) => r.slice(0, -1))}>Remove the last wall</button>
      </div>
      <p className="muted small">A corner that "sticks into the room" is like the inside corner of an L. Angles are the inside angle of the room: a normal corner is 90°.</p>
    </div>
  );
}

type Pt = [number, number];

/**
 * Drawing a room: click to put down corners on a plan with a 500 mm grid (corners land on 50 mm
 * steps and line up square with the last corner when close), then click the first corner to close
 * it. The drawing becomes wall-by-wall measurements that can then be corrected to the tape.
 */
export function DrawPad({ onDone }: { onDone: (rows: WallRow[]) => void }) {
  const [pts, setPts] = useState<Pt[]>([]);
  const [hover, setHover] = useState<Pt | null>(null);
  const svg = useRef<SVGSVGElement>(null);
  const W = 10000, H = 7000; // mm shown
  const at = (e: { clientX: number; clientY: number }): Pt => {
    const el = svg.current!;
    const p = el.createSVGPoint();
    p.x = e.clientX; p.y = e.clientY;
    const r = p.matrixTransform(el.getScreenCTM()!.inverse());
    return [r.x, H - r.y];
  };
  const snap = (p: Pt): Pt => {
    let q: Pt = [Math.round(p[0] / 50) * 50, Math.round(p[1] / 50) * 50];
    const last = pts[pts.length - 1];
    if (last) {
      const d: Pt = [q[0] - last[0], q[1] - last[1]];
      const ang = Math.abs(Math.atan2(d[1], d[0]) * 180 / Math.PI);
      if (ang < 6 || ang > 174) q = [q[0], last[1]];
      else if (Math.abs(ang - 90) < 6) q = [last[0], q[1]];
      // Line up with the first corner too, so the last wall can close square.
      const f = pts[0];
      if (pts.length >= 2 && Math.abs(q[0] - f[0]) < 150) q = [f[0], q[1]];
      if (pts.length >= 2 && Math.abs(q[1] - f[1]) < 150) q = [q[0], f[1]];
    }
    return q;
  };
  const nearFirst = (p: Pt) => pts.length >= 3 && Math.hypot(p[0] - pts[0][0], p[1] - pts[0][1]) < 250;
  const finish = (ps: Pt[]) => {
    // Go round anticlockwise (walls on your right), the way the measurements are read.
    const area = ps.reduce((a, p, i) => a + p[0] * ps[(i + 1) % ps.length][1] - ps[(i + 1) % ps.length][0] * p[1], 0);
    const q = area < 0 ? [...ps].reverse() : ps;
    const n = q.length;
    const rows: WallRow[] = q.map((a, i) => {
      const b = q[(i + 1) % n], c = q[(i + 2) % n];
      const d1: Pt = [b[0] - a[0], b[1] - a[1]], d2: Pt = [c[0] - b[0], c[1] - b[1]];
      const turn = Math.atan2(d1[0] * d2[1] - d1[1] * d2[0], d1[0] * d2[0] + d1[1] * d2[1]) * 180 / Math.PI;
      const corner = Math.round((180 - turn) * 10) / 10;
      return {
        length: Math.round(Math.hypot(d1[0], d1[1]) / 10) * 10,
        corner: Math.abs(corner - 90) < 0.5 ? "square" : Math.abs(corner - 270) < 0.5 ? "inward" : "other",
        other: corner,
      };
    });
    onDone(rows);
  };
  const click = (e: { clientX: number; clientY: number }) => {
    const p = snap(at(e));
    if (nearFirst(p)) { finish(pts); return; }
    const last = pts[pts.length - 1];
    if (last && Math.hypot(p[0] - last[0], p[1] - last[1]) < 100) return;
    setPts([...pts, p]);
  };
  const y = (v: number) => H - v;
  const h = hover ? snap(hover) : null;
  const last = pts[pts.length - 1];
  const grid: ReactElement[] = [];
  for (let x = 0; x <= W; x += 500) grid.push(<line key={`x${x}`} x1={x} y1={0} x2={x} y2={H} className={x % 1000 === 0 ? "dp-major" : "dp-minor"} />);
  for (let v = 0; v <= H; v += 500) grid.push(<line key={`y${v}`} x1={0} y1={v} x2={W} y2={v} className={v % 1000 === 0 ? "dp-major" : "dp-minor"} />);
  return (
    <div className="draw-pad">
      <p className="muted small">Click to put down each corner of the room in turn. Grid squares are 500 mm (bold lines every metre). Click the first corner again to close the room. You can correct every length afterwards.</p>
      <svg ref={svg} viewBox={`0 0 ${W} ${H}`} className="dp-svg" role="img" aria-label="Drawing area"
        onPointerMove={(e) => setHover(at(e))} onPointerLeave={() => setHover(null)} onClick={click}>
        {grid}
        {pts.length >= 2 && <polyline points={pts.map((p) => `${p[0]},${y(p[1])}`).join(" ")} className="dp-line" />}
        {last && h && <line x1={last[0]} y1={y(last[1])} x2={h[0]} y2={y(h[1])} className="dp-rubber" />}
        {last && h && (
          <text x={(last[0] + h[0]) / 2} y={y((last[1] + h[1]) / 2) - 120} className="dp-len" textAnchor="middle">{mmText(Math.round(Math.hypot(h[0] - last[0], h[1] - last[1]) / 10) * 10)}</text>
        )}
        {pts.map((p, i) => <circle key={i} cx={p[0]} cy={y(p[1])} r={i === 0 && h && nearFirst(h) ? 140 : 80} className={`dp-corner ${i === 0 ? "first" : ""}`} />)}
        {h && !last && <circle cx={h[0]} cy={y(h[1])} r={60} className="dp-corner ghost" />}
      </svg>
      <div className="wbw-actions">
        <button className="btn sm" disabled={pts.length === 0} onClick={() => setPts(pts.slice(0, -1))}>Undo the last corner</button>
        <button className="btn sm" disabled={pts.length === 0} onClick={() => setPts([])}>Start again</button>
        <span className="spacer" />
        <button className="btn primary sm" disabled={pts.length < 3} onClick={() => finish(pts)}>Close the room ({pts.length} corners)</button>
      </div>
    </div>
  );
}
