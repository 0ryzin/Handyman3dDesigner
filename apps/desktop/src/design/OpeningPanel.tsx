import { useState } from "react";
import { designApi, DesignView, Edit, errorText, OpeningSpec, OpeningView, RoomView } from "../api";
import { Icon } from "../components/Icon";
import { LengthInput, mmText } from "./units";

const NUDGE = 50;

/**
 * Everything about the selected door or window, in the side panel: where it is (typed from either
 * corner, or nudged), its size, window height above the floor, hinges and opening direction, and
 * an Open/Close control for doors that only changes the view.
 */
export function OpeningPanel({ projectId, room, opening, apply, onView, onRemove, onClose }: {
  projectId: number;
  room: RoomView;
  opening: OpeningView;
  apply: (e: Edit, done?: string) => Promise<boolean>;
  onView: (v: DesignView) => void;
  onRemove: () => void;
  onClose: () => void;
}) {
  const [doorBusy, setDoorBusy] = useState(false);
  const [doorError, setDoorError] = useState<string | null>(null);
  const wall = room.walls[opening.wall];
  const len = wall?.lengthMm ?? 0;
  const isDoor = opening.kind === "door" || opening.kind === "doubleDoor";
  const isWindow = opening.kind === "window" || opening.kind === "fixedWindow";
  const spec: OpeningSpec = {
    label: opening.label, kind: opening.kind, wall: opening.wall, from: opening.from, distanceMm: opening.distanceMm,
    widthMm: opening.widthMm, heightMm: opening.heightMm, sillMm: opening.sillMm, hinge: opening.hinge, swing: opening.swing,
  };
  const change = (p: Partial<OpeningSpec>) => apply({ edit: "setOpening", opening: { ...spec, ...p } });
  const fromLeft = opening.fromLeftMm ?? 0;
  const fromRight = opening.fromRightMm ?? 0;

  /** Keep the corner it's measured from, but give the distance as typed/nudged. */
  function moveTo(fromRightMm: number) {
    const s = Math.max(0, Math.min(len - opening.widthMm, Math.round(fromRightMm)));
    if (opening.from === "left") return change({ distanceMm: Math.round(len - s - opening.widthMm) });
    return change({ from: "right", distanceMm: s });
  }
  async function setOpen(deg: number) {
    setDoorBusy(true);
    try { onView(await designApi.setDoorOpen(projectId, opening.label, deg)); setDoorError(null); }
    catch (e) { setDoorError(errorText(e)); }
    finally { setDoorBusy(false); }
  }

  return (
    <section className="d-card sel-card">
      <button className="icon-btn close-sel" onClick={onClose} aria-label="Close"><Icon name="close" size={16} /></button>
      <h3>{opening.label} · {opening.name}</h3>
      <p className="muted small">On wall {wall?.label} ({mmText(len)}). Drag it in the 3D room, or type below.</p>
      {opening.problem && <p className="problem">{opening.problem}</p>}

      <div className="pos-readout">
        <span><small>Left corner</small><strong>{mmText(fromLeft)}</strong></span>
        <span className="pos-bar"><span style={{ left: `${(fromRight / Math.max(len, 1)) * 100}%`, width: `${(opening.widthMm / Math.max(len, 1)) * 100}%` }} /></span>
        <span><small>Right corner</small><strong>{mmText(fromRight)}</strong></span>
      </div>
      <p className="muted small">"Left" and "right" are as you stand in the room facing wall {wall?.label}.</p>
      <div className="wbw-actions">
        <button className="btn sm" title={`Move ${NUDGE} mm to the left`} onClick={() => moveTo(fromRight + NUDGE)}>◀ Left</button>
        <button className="btn sm" title="Put it in the middle of the wall" onClick={() => change({ from: "centre", distanceMm: 0 })}>Middle</button>
        <button className="btn sm" title={`Move ${NUDGE} mm to the right`} onClick={() => moveTo(fromRight - NUDGE)}>Right ▶</button>
      </div>
      <div className="grid2">
        <LengthInput label="From the left corner" value={Math.round(fromLeft)} width={90}
          onCommit={(v) => v != null && Math.round(v) !== Math.round(fromLeft) && change({ from: "left", distanceMm: v })} />
        <LengthInput label="From the right corner" value={Math.round(fromRight)} width={90}
          onCommit={(v) => v != null && Math.round(v) !== Math.round(fromRight) && change({ from: "right", distanceMm: v })} />
      </div>
      <div className="grid2">
        <LengthInput label="Width" value={opening.widthMm} width={90} onCommit={(v) => v && v !== opening.widthMm && change({ widthMm: v })} />
        <LengthInput label="Height" value={opening.heightMm} width={90} onCommit={(v) => v && v !== opening.heightMm && change({ heightMm: v })} />
      </div>
      {isWindow && (
        <LengthInput label="Height above the floor (to the sill)" value={opening.sillMm} width={90}
          onCommit={(v) => v != null && v !== opening.sillMm && change({ sillMm: v })} />
      )}
      {isDoor && (
        <>
          {opening.kind === "door" && (
            <div className="field-row">
              <span className="len-label">Hinges</span>
              <div className="seg sm" role="radiogroup" aria-label="Hinges">
                <button role="radio" aria-checked={opening.hinge === "left"} className={opening.hinge === "left" ? "on" : ""} onClick={() => opening.hinge !== "left" && change({ hinge: "left" })}>Left</button>
                <button role="radio" aria-checked={opening.hinge === "right"} className={opening.hinge === "right" ? "on" : ""} onClick={() => opening.hinge !== "right" && change({ hinge: "right" })}>Right</button>
              </div>
            </div>
          )}
          <div className="field-row">
            <span className="len-label">Opens</span>
            <div className="seg sm" role="radiogroup" aria-label="Opens">
              <button role="radio" aria-checked={opening.swing === "in"} className={opening.swing === "in" ? "on" : ""} onClick={() => opening.swing !== "in" && change({ swing: "in" })}>Into the room</button>
              <button role="radio" aria-checked={opening.swing === "out"} className={opening.swing === "out" ? "on" : ""} onClick={() => opening.swing !== "out" && change({ swing: "out" })}>Outwards</button>
            </div>
          </div>
          <div className="door-open">
            <button className="btn sm" disabled={doorBusy} onClick={() => setOpen(opening.openDegrees > 0 ? 0 : 90)}>
              {opening.openDegrees > 0 ? "Close the door" : "Open the door"}
            </button>
            <input type="range" min={0} max={90} step={5} value={opening.openDegrees} aria-label="How far open"
              onChange={(e) => setOpen(Number(e.target.value))} />
            <span className="muted small">{opening.openDegrees}°</span>
          </div>
          <p className="muted small">Opening the door only changes the view. It doesn't move anything.</p>
          {opening.swingNote && opening.openDegrees > 0 && <p className="notice small">{opening.swingNote}</p>}
          {doorError && <p className="problem">{doorError}</p>}
        </>
      )}
      <div className="wbw-actions">
        <button className="btn sm danger" onClick={onRemove}><Icon name="trash" size={14} /> Remove</button>
      </div>
    </section>
  );
}
