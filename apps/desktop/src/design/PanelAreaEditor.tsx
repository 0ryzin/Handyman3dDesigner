import { useEffect, useState } from "react";
import { DesignView, designApi, Edit, FitJoin, LibraryProduct, MaterialLine, money, PanelArea, RoomView } from "../api";
import { Icon } from "../components/Icon";
import { LengthInput, mmText } from "./units";

/** A panel product's sheet: width and height (mm), from its three sizes (the smallest is the thickness). */
export function sheetOf(p: { widthMm: number; heightMm: number; depthMm: number }): [number, number] {
  const d = [p.widthMm, p.heightMm, p.depthMm].sort((a, b) => a - b);
  return d[1] > 0 && d[2] > 0 ? [d[1], d[2]] : [1000, 2400];
}

const JOIN_NAME: Record<FitJoin["kind"], string> = {
  straight: "Straight join",
  internalCorner: "Inside corner",
  externalCorner: "Outside corner",
  edge: "Open edge",
  top: "Top edge",
};

/**
 * One placed run of wall panels: its product, where it is on the wall (along and up), quick ways
 * to extend it, the finish of its trims, and what Smart Fit found where it meets other panels,
 * corners and open edges, with the profiles and their prices.
 */
export function PanelAreaEditor({ projectId, view, area, product, apply, onClose, onRemove }: {
  projectId: number;
  view: DesignView;
  area: PanelArea;
  product: LibraryProduct | undefined;
  apply: (e: Edit, done?: string) => Promise<boolean>;
  onClose: () => void;
  onRemove: () => void;
}) {
  const room = view.room as RoomView;
  const w = room.walls[area.wall];
  const [sheetW, sheetH] = product ? sheetOf(product) : [1000, 2400];
  const [joins, setJoins] = useState<FitJoin[]>([]);
  const [trims, setTrims] = useState<MaterialLine[]>([]);
  const [finishes, setFinishes] = useState<string[]>([]);
  useEffect(() => {
    designApi.smartfitJoins(projectId).then(setJoins).catch(() => setJoins([]));
    designApi.materials(projectId).then((m) => setTrims(m.filter((l) => l.kind === "trims"))).catch(() => setTrims([]));
  }, [projectId, view]);
  useEffect(() => { designApi.smartfitFinishes(area.key).then(setFinishes).catch(() => setFinishes([])); }, [area.key]);
  const set = (patch: Partial<PanelArea>, done: string) => apply({ edit: "setPanels", area: { ...area, ...patch } }, done);
  const mine = joins.filter((j) => j.areas.includes(area.id));
  const sheets = Math.ceil((area.toMm - area.fromMm) / sheetW - 1e-6);
  const others = (room.panelAreas ?? []).filter((a) => a.wall === area.wall && a.id !== area.id);
  const nextStop = Math.min(w.lengthMm, ...others.filter((a) => a.fromMm >= area.toMm - 1).map((a) => a.fromMm));
  const prevStop = Math.max(0, ...others.filter((a) => a.toMm <= area.fromMm + 1).map((a) => a.toMm));
  return (
    <section className="d-card sel-card">
      <button className="icon-btn close-sel" onClick={onClose} aria-label="Close"><Icon name="close" size={16} /></button>
      <h3>Wall panels on wall {w.label}</h3>
      <p className="small"><strong>{product?.name ?? area.key}</strong></p>
      <p className="muted small">{product?.retailer}{product?.code ? ` · ${product.code}` : ""} · each panel {mmText(sheetW)} × {mmText(sheetH)}{product?.pricePence ? ` · ${money(product.pricePence)}` : ""}</p>
      <div className="row2">
        <label className="small">From (along the wall)<LengthInput value={area.fromMm} onCommit={(v) => v != null && set({ fromMm: v }, "Moved the panels")} /></label>
        <label className="small">To<LengthInput value={area.toMm} onCommit={(v) => v != null && set({ toMm: v }, "Changed the panels' width")} /></label>
      </div>
      <div className="row2">
        <label className="small">Bottom (from the floor)<LengthInput value={area.bottomMm} onCommit={(v) => v != null && set({ bottomMm: v }, "Moved the panels up or down")} /></label>
        <label className="small">Top<LengthInput value={area.topMm} onCommit={(v) => v != null && set({ topMm: v }, "Changed the panels' height")} /></label>
      </div>
      <p className="muted small">{mmText(area.toMm - area.fromMm)} wide, {mmText(area.topMm - area.bottomMm)} high: {sheets} panel{sheets === 1 ? "" : "s"} side by side{area.topMm - area.bottomMm > sheetH + 1 ? ` (taller than one panel: a joint is needed above ${mmText(area.bottomMm + sheetH)})` : ""}.</p>
      <div className="wbw-actions">
        {area.toMm < nextStop - 1 && <button className="btn sm" onClick={() => set({ toMm: Math.min(nextStop, area.toMm + sheetW) }, "Added a panel")}><Icon name="plus" size={14} /> One more panel</button>}
        {area.toMm < nextStop - 1 && <button className="btn sm" onClick={() => set({ toMm: nextStop }, "Panels run to the end")}>Run to {nextStop >= w.lengthMm - 1 ? "the corner" : "the next panels"} →</button>}
        {area.fromMm > prevStop + 1 && <button className="btn sm" onClick={() => set({ fromMm: prevStop }, "Panels run back")}>← Run to {prevStop <= 1 ? "the corner" : "the panels before"}</button>}
        {area.topMm < room.ceilingMm - 1 && <button className="btn sm" onClick={() => set({ topMm: Math.min(room.ceilingMm, area.bottomMm + sheetH) }, "Panels up to full height")}>Full panel height ↑</button>}
      </div>
      {finishes.length > 0 && (
        <label className="small">Trims and joins finish
          <select className="input" value={area.trimFinish || finishes[0]} onChange={(e) => set({ trimFinish: e.target.value }, `Trims: ${e.target.value}`)}>
            {finishes.map((f) => <option key={f} value={f}>{f}</option>)}
          </select>
        </label>
      )}
      <div className="smartfit">
        <h4>Smart Fit <span className="muted small">how these panels meet</span></h4>
        {mine.length === 0 ? <p className="muted small">Nothing to finish yet.</p> : (
          <ul className="fit-list">
            {mine.map((j, i) => {
              const t = j.product ? trims.find((l) => l.key === j.product) : undefined;
              return (
                <li key={i}>
                  <span className="fit-kind">{JOIN_NAME[j.kind]}</span>
                  <span className="small">{j.reason}</span>
                  {t && <span className="small fit-product">{t.name}</span>}
                  {j.role && (j.alternatives.length > 0 || j.overridden) && j.areas[0] === area.id && (
                    <label className="small fit-choice">Use
                      <select className="input" value={area.fitChoices?.[j.role] ?? ""} onChange={(e) => {
                        const v = e.target.value;
                        const next = { ...(area.fitChoices ?? {}) };
                        if (v) next[j.role] = v; else delete next[j.role];
                        void set({ fitChoices: next }, v === "none" ? "Left a profile out" : v ? "Chose a different profile" : "Back to Smart Fit's choice");
                      }}>
                        <option value="">Smart Fit's choice{j.suggested ? "" : " (none found)"}</option>
                        {j.alternatives.map((k, n) => <option key={k} value={k}>{j.alternativeNames[n] ?? k}</option>)}
                        <option value="none">Leave it out (I'll finish this edge another way)</option>
                      </select>
                    </label>
                  )}
                </li>
              );
            })}
          </ul>
        )}
        {trims.length > 0 && (
          <table className="fit-table small">
            <tbody>
              {trims.map((l) => (
                <tr key={l.key}>
                  <td>{l.name}<div className="muted">{l.retailer} {l.code}{l.notes.length ? ` · ${l.notes.join(" ")}` : ""}</div></td>
                  <td className="num">{l.buyQty} × {money(l.unitPricePence)}</td>
                  <td className="num">{money(l.totalPence)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
        <p className="muted small">The profiles for every panel in the room, in the basket with their prices. Profiles that come in a panel kit aren't bought twice.</p>
      </div>
      <div className="wbw-actions">
        <button className="btn sm danger" onClick={onRemove}><Icon name="trash" size={14} /> Remove these panels</button>
      </div>
    </section>
  );
}
