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
const WINDOW_STYLES: [string, string][] = [["", "Casement (opening + fixed)"], ["sideHung", "Side-hung"], ["topHung", "Top-hung"], ["bottomHung", "Bottom-hung awning (opens outwards)"], ["multi", "Several sections (choose which open)"], ["tiltTurn", "Tilt-and-turn"], ["french", "French casement"], ["sliding", "Sliding"], ["sash", "Traditional sliding sash"], ["fixed", "Fixed"]];
/** Each section of a multi-section window: fixed, or how it opens (as seen from inside). */
const SECTION_TYPES: [string, string][] = [["F", "Fixed"], ["L", "Opens, hinged left"], ["R", "Opens, hinged right"], ["T", "Top-hung"], ["B", "Bottom-hung"]];
const DOOR_STYLES: [string, string][] = [["", "Panel door"], ["flush", "Flush door"], ["glazed", "Glazed door"], ["partGlazed", "Part-glazed door"], ["external", "External door (glazed top)"], ["sliding", "Sliding door (on the wall)"], ["pocket", "Pocket door (into the wall)"], ["bifold", "Bifold door"]];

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
    style: opening.style ?? "", options: opening.options ?? {},
  };
  const setOpt = (k: string, v: string) => change({ options: { ...(spec.options ?? {}), [k]: v } });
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
      {(isDoor || isWindow) && (
        <div className="opening-style">
          <h4>Type and look</h4>
          {isWindow && opening.kind === "window" && (
            <label className="small">Window type
              <select className="input" value={spec.style} onChange={(e) => change({ style: e.target.value })}>
                {WINDOW_STYLES.map(([v, l]) => <option key={v} value={v}>{l}</option>)}
              </select>
            </label>
          )}
          {isWindow && opening.kind === "window" && (spec.style === "bottomHung" || (spec.style === "multi" && (spec.options?.sections ?? "").includes("B"))) && (
            <label className="check small">
              <input type="checkbox" checked={spec.options?.shownOpen === "yes"} onChange={(e) => setOpt("shownOpen", e.target.checked ? "yes" : "no")} />
              Show the bottom-hung part open (tipped out about 45°)
            </label>
          )}
          {isWindow && (
            <>
              {opening.kind === "window" && ["", "sideHung", "tiltTurn"].includes(spec.style ?? "") && (
                <label className="small">{spec.style ? "Hinged on (as seen from inside)" : "Opening part (as seen from inside)"}
                  <select className="input" value={spec.options?.hinged ?? (spec.style ? "right" : "left")} onChange={(e) => setOpt("hinged", e.target.value)}>
                    {spec.style
                      ? <><option value="left">Left (handle on the right)</option><option value="right">Right (handle on the left)</option></>
                      : <><option value="left">Left, hinged on the left</option><option value="right">Right, hinged on the right (mirrored)</option></>}
                  </select>
                </label>
              )}
              {opening.kind === "window" && spec.style === "multi" && (() => {
                const secs = (spec.options?.sections ?? "L,F,R").split(",");
                const setSecs = (v: string[]) => setOpt("sections", v.join(","));
                return (
                  <div className="ms-sections">
                    <label className="small">Sections
                      <select className="input" value={secs.length} onChange={(e) => {
                        const n = Number(e.target.value);
                        setSecs(Array.from({ length: n }, (_, i) => secs[i] ?? "F"));
                      }}>
                        {[2, 3, 4, 5].map((n) => <option key={n} value={n}>{n}</option>)}
                      </select>
                    </label>
                    {secs.map((c, i) => (
                      <label key={i} className="small">Section {i + 1} (from the left)
                        <select className="input" value={c} onChange={(e) => setSecs(secs.map((x, j) => (j === i ? e.target.value : x)))}>
                          {SECTION_TYPES.map(([v, l]) => <option key={v} value={v}>{l}</option>)}
                        </select>
                      </label>
                    ))}
                    <label className="check"><input type="checkbox" checked={spec.options?.mirror === "yes"} onChange={(e) => setOpt("mirror", e.target.checked ? "yes" : "no")} /> Mirror (swap left and right)</label>
                  </div>
                );
              })()}
              <label className="small">Panes (across × down, per sash)
                <select className="input" value={spec.options?.panes ?? "1x1"} onChange={(e) => setOpt("panes", e.target.value)}>
                  {["1x1", "2x1", "1x2", "2x2", "3x2", "2x3", "3x3"].map((p) => <option key={p} value={p}>{p.replace("x", " × ")}</option>)}
                </select>
              </label>
              <label className="small">Frame colour
                <select className="input" value={spec.options?.frame ?? "white"} onChange={(e) => setOpt("frame", e.target.value)}>
                  <option value="white">White</option><option value="anthracite">Anthracite grey</option><option value="oak">Oak effect</option><option value="black">Black</option>
                </select>
              </label>
            </>
          )}
          {isDoor && (
            <>
              <label className="small">Door type
                <select className="input" value={spec.style} onChange={(e) => change({ style: e.target.value })}>
                  {DOOR_STYLES.filter(([v]) => opening.kind === "door" || !["sliding", "pocket", "bifold"].includes(v)).map(([v, l]) => <option key={v} value={v}>{l}</option>)}
                </select>
              </label>
              <label className="small">Colour
                <select className="input" value={spec.options?.colour ?? "white"} onChange={(e) => setOpt("colour", e.target.value)}>
                  <option value="white">White</option><option value="oak">Oak</option><option value="grey">Grey</option><option value="navy">Navy</option><option value="sage">Sage green</option><option value="black">Black</option>
                </select>
              </label>
              {!["sliding", "pocket", "bifold"].includes(spec.style ?? "") && (
                <>
                  <label className="small">Handles
                    <select className="input" value={spec.options?.handle ?? (spec.style === "external" ? "plate" : "lever")} onChange={(e) => setOpt("handle", e.target.value)}>
                      <option value="lever">Lever on a round rose</option><option value="plate">Lever on a backplate with keyhole</option><option value="knob">Round knob</option>
                    </select>
                  </label>
                  <label className="small">Handle and hinge finish
                    <select className="input" value={spec.options?.ironmongery ?? "satin"} onChange={(e) => setOpt("ironmongery", e.target.value)}>
                      <option value="satin">Satin chrome</option><option value="chrome">Polished chrome</option><option value="black">Matt black</option><option value="brass">Brushed brass</option>
                    </select>
                  </label>
                  <label className="small">Hinges
                    <select className="input" value={spec.options?.hinges ?? (spec.style === "external" ? "3" : "2")} onChange={(e) => setOpt("hinges", e.target.value)}>
                      <option value="2">2 hinges</option><option value="3">3 hinges</option>
                    </select>
                  </label>
                </>
              )}
              {opening.kind === "doubleDoor" && <p className="muted small">French doors: choose “Glazed door” for a pair of glazed doors.</p>}
            </>
          )}
          <label className="small">Glass
            <select className="input" value={spec.options?.glass ?? "clear"} onChange={(e) => setOpt("glass", e.target.value)}>
              <option value="clear">Clear</option><option value="frosted">Frosted (satin, acid-etched look)</option><option value="obscure">Obscure patterned</option><option value="privacy">Privacy (most obscure)</option>
            </select>
          </label>
        </div>
      )}
      <div className="wbw-actions">
        <button className="btn sm danger" onClick={onRemove}><Icon name="trash" size={14} /> Remove</button>
      </div>
    </section>
  );
}
