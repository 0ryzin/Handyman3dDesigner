import { useEffect, useState } from "react";
import { designApi, DesignView, errorText, OpeningSpec, OpeningType, RoomView } from "../api";
import { Modal } from "../components/Modal";
import { PlanPreview } from "./PlanPreview";
import { LengthInput, mmText } from "./units";

let typesCache: OpeningType[] | null = null;

const PICTURES: Record<OpeningSpec["kind"], string> = {
  door: "M30 90V15h40v75M58 55h4",
  doubleDoor: "M15 90V15h70v75M50 15v75M44 55h3M53 55h3",
  window: "M20 25h60v50H20zM50 25v50M20 50h30",
  fixedWindow: "M30 25h40v50H30z",
  opening: "M30 90V15h40v75",
};

/** Add or change a door, window or opening, in plain words. The engine checks that it fits. */
export function OpeningForm({ projectId, room, existing, wall, kind, onSaved, onClose }: {
  projectId: number;
  room: RoomView;
  existing?: OpeningSpec;
  wall?: number;
  kind?: OpeningSpec["kind"];
  onSaved: (v: DesignView) => void;
  onClose: () => void;
}) {
  const [types, setTypes] = useState<OpeningType[]>(typesCache ?? []);
  const [o, setO] = useState<OpeningSpec>(existing ?? {
    label: "", kind: kind ?? "door", wall: wall ?? 0, from: "centre", distanceMm: 0,
    widthMm: 838, heightMm: 2040, sillMm: 0, hinge: "left", swing: "in",
  });
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const set = (p: Partial<OpeningSpec>) => { setO((x) => ({ ...x, ...p })); setError(null); };

  useEffect(() => {
    if (typesCache) return;
    designApi.openingTypes().then((t) => { typesCache = t; setTypes(t); }).catch(() => undefined);
  }, []);
  // A new opening takes the standard size for its type.
  useEffect(() => {
    if (existing) return;
    const t = types.find((x) => x.kind === o.kind);
    if (t) set({ widthMm: t.widthMm, heightMm: t.heightMm, sillMm: t.sillMm });
  }, [o.kind, types]); // eslint-disable-line react-hooks/exhaustive-deps

  const isDoor = o.kind === "door" || o.kind === "doubleDoor";
  const isWindow = o.kind === "window" || o.kind === "fixedWindow";
  const wallInfo = room.walls[o.wall];
  const thing = isDoor ? "door" : isWindow ? "window" : "opening";

  async function save() {
    setBusy(true);
    try { onSaved(await designApi.apply(projectId, { edit: "setOpening", opening: o })); }
    catch (e) { setError(errorText(e)); }
    finally { setBusy(false); }
  }

  return (
    <Modal title={existing ? `Change ${existing.label}` : "Add a door or window"} onClose={onClose} wide>
      <div className="form opening-form">
        {!existing && (
          <div className="type-row" role="radiogroup" aria-label="Type">
            {(types.length ? types : [{ kind: "door", name: "Single door" }, { kind: "window", name: "Casement window" }] as OpeningType[]).map((t) => (
              <button key={t.kind} role="radio" aria-checked={o.kind === t.kind} className={`type-tile ${o.kind === t.kind ? "on" : ""}`}
                onClick={() => set({ kind: t.kind })}>
                <svg viewBox="0 0 100 100" aria-hidden="true"><path d={PICTURES[t.kind]} /></svg>
                <span>{t.name}</span>
              </button>
            ))}
          </div>
        )}
        <div className="opening-grid">
          <div>
            <p className="muted small">Which wall is it on? Click a wall on the plan, or choose it here.</p>
            <PlanPreview room={room} selectedWall={o.wall} onWallClick={(i) => set({ wall: i })} selectedOpening={existing?.label} height={220} />
            <select className="input" value={o.wall} onChange={(e) => set({ wall: Number(e.target.value) })} aria-label="Wall">
              {room.walls.map((w) => <option key={w.index} value={w.index}>Wall {w.label} ({mmText(w.lengthMm)})</option>)}
            </select>
          </div>
          <div className="opening-fields">
            <fieldset>
              <legend>Where is it along the wall?</legend>
              <p className="muted small">As you stand inside the room facing wall {wallInfo?.label}.</p>
              <label className="check"><input type="radio" checked={o.from === "centre"} onChange={() => set({ from: "centre" })} /> In the middle of the wall</label>
              <label className="check"><input type="radio" checked={o.from === "left"} onChange={() => set({ from: "left" })} /> Measured from the left-hand corner</label>
              <label className="check"><input type="radio" checked={o.from === "right"} onChange={() => set({ from: "right" })} /> Measured from the right-hand corner</label>
              {o.from !== "centre" && (
                <LengthInput label={`Distance from the ${o.from}-hand corner to the edge of the ${thing}`} value={o.distanceMm || null}
                  onCommit={(v) => set({ distanceMm: v ?? 0 })} />
              )}
            </fieldset>
            <div className="grid2">
              <LengthInput label="Width" value={o.widthMm} onCommit={(v) => set({ widthMm: v ?? 0 })} hint="The hole in the wall" />
              <LengthInput label="Height" value={o.heightMm} onCommit={(v) => set({ heightMm: v ?? 0 })} />
            </div>
            {isWindow && <LengthInput label="Height of the window sill from the floor" value={o.sillMm} onCommit={(v) => set({ sillMm: v ?? 0 })} />}
            {isDoor && (
              <div className="grid2">
                {o.kind === "door" && (
                  <label>Hinges
                    <select className="input" value={o.hinge} onChange={(e) => set({ hinge: e.target.value as "left" | "right" })}>
                      <option value="left">On the left (as you face it from inside)</option>
                      <option value="right">On the right (as you face it from inside)</option>
                    </select>
                  </label>
                )}
                <label>Opens
                  <select className="input" value={o.swing} onChange={(e) => set({ swing: e.target.value as "in" | "out" })}>
                    <option value="in">Into this room</option>
                    <option value="out">Out of this room</option>
                  </select>
                </label>
              </div>
            )}
          </div>
        </div>
        {error && <p className="problem">{error}</p>}
        <footer className="modal-foot">
          <button className="btn" onClick={onClose}>Cancel</button>
          <button className="btn primary" disabled={busy} onClick={save}>{existing ? "Save changes" : `Add the ${thing}`}</button>
        </footer>
      </div>
    </Modal>
  );
}
