import { useEffect, useMemo, useRef, useState } from "react";
import { designApi, DesignView, errorText, Outline, Project, RoomRecipe, RoomView, roomLabel } from "../api";
import { Icon } from "../components/Icon";
import { CEILING_DEFAULT, Layout, outlineFrom, READY_MADE, SIMPLE, WALL_DEFAULT } from "./layouts";
import { PlanPreview } from "./PlanPreview";
import { LengthInput, mmText } from "./units";

type Method = "simple" | "readyMade" | "walls";

const METHODS: { id: Method | "draw"; title: string; text: string; icon: string; soon?: boolean }[] = [
  { id: "simple", title: "Simple room", text: "A square or rectangular room. You only need the width and length.", icon: "10,25 90,25 90,80 10,80" },
  { id: "readyMade", title: "Ready-made layout", text: "Pick a common shape, such as an L-shaped room or a chimney breast, then type its measurements.", icon: "10,10 55,10 55,40 90,40 90,90 10,90" },
  { id: "walls", title: "Measure wall by wall", text: "Go round the room and type each wall's length and what each corner is like, the way you wrote them down on site.", icon: "12,30 48,12 88,26 80,84 22,78" },
  { id: "draw", title: "Draw it", text: "Click to mark the corners on a plan, then adjust the lengths.", icon: "15,80 15,20 60,20 85,55 60,80", soon: true },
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
        <h2>{method === "simple" ? "Simple room" : method === "readyMade" ? (layout ? layout.name : "Choose a layout") : "Measure wall by wall"}</h2>
      </div>

      {method === "readyMade" && !layout ? (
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
            {method === "simple" && (
              <div className="seg" role="radiogroup" aria-label="Shape">
                {SIMPLE.map((l) => (
                  <button key={l.kind} role="radio" aria-checked={layout?.kind === l.kind} className={layout?.kind === l.kind ? "on" : ""}
                    onClick={() => chooseLayout(l)}>{l.name}</button>
                ))}
              </div>
            )}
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

      {(method !== "readyMade" || layout) && (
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

interface WallRow { length: number | null; corner: "square" | "inward" | "other"; other: number }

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
