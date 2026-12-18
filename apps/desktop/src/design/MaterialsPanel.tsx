import { useEffect, useState } from "react";
import { api, Basket, BASKET_CHANGED, designApi, errorText, MaterialLine, money } from "../api";
import { Modal } from "../components/Modal";
import { Icon } from "../components/Icon";

const UNIT: Record<string, [string, string]> = {
  pack: ["pack", "packs"], panel: ["panel", "panels"], tile: ["tile", "tiles"], piece: ["piece", "pieces"],
};
function qty(n: number, unit: string) {
  const u = UNIT[unit] ?? [unit, unit + "s"];
  return `${n} ${n === 1 ? u[0] : u[1]}`;
}

/**
 * Floor and wall materials worked out from the room: pieces at their real sizes, the cut ones,
 * what to buy (packs, panels or tiles), the waste and the cost. Updates whenever the room or a
 * finish changes. "Add to Basket" puts in the quantity the room needs; that basket line then
 * follows the room.
 */
export function MaterialsPanel({ projectId, version, coats, onCoats }: { projectId: number; version: unknown; coats?: number; onCoats?: (n: number) => void }) {
  const [lines, setLines] = useState<MaterialLine[] | null>(null);
  const [basket, setBasket] = useState<Basket | null>(null);
  const [plan, setPlan] = useState<MaterialLine | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let alive = true;
    designApi.materials(projectId).then((l) => alive && setLines(l)).catch((e) => alive && setError(errorText(e)));
    return () => { alive = false; };
  }, [projectId, version]);
  useEffect(() => {
    let alive = true;
    const f = () => api.getBasket(projectId).then((b) => alive && setBasket(b)).catch(() => undefined);
    void f();
    window.addEventListener(BASKET_CHANGED, f);
    return () => { alive = false; window.removeEventListener(BASKET_CHANGED, f); };
  }, [projectId]);

  if (error) return <p className="problem small">{error}</p>;
  if (!lines) return null;
  if (lines.length === 0) {
    return <p className="muted small">Choose a real floor, wall panel, tile or paint product (Floor, All walls, one wall, the ceiling or a tiled band) and its quantities appear here.</p>;
  }
  const hasPaint = lines.some((l) => l.kind === "paint");
  const inBasket = (l: MaterialLine) => basket?.items.find((i) => i.code === l.code && i.retailer === l.retailer);
  return (
    <div className="mat-list">
      {hasPaint && onCoats && (
        <div className="smart-paint-head">
          <strong>Smart Paint</strong>
          <label className="small">Coats
            <select className="input sm" value={coats ?? 2} onChange={(e) => onCoats(Number(e.target.value))}>
              {[1, 2, 3].map((n) => <option key={n} value={n}>{n}</option>)}
            </select>
          </label>
          <span className="muted small">Two coats is usual; new plaster or a big colour change may need three.</span>
        </div>
      )}
      {lines.map((l) => {
        const line = inBasket(l);
        return (
          <article key={l.key} className={`mat-line mat-${l.kind}`}>
            <strong>{l.name}</strong>
            <span className="muted small">{l.retailer} · code {l.code} · {l.surfaces.join(", ")}</span>
            <dl className="mat-nums">
              {l.kind !== "trims" && <div><dt>{l.kind === "paint" ? "Area to paint" : "Area"}</dt><dd>{l.areaM2.toFixed(2)} m²</dd></div>}
              {l.kind !== "paint" && l.kind !== "trims" && (l.fullPieces > 0 || l.cutPieces.length > 0) && <div><dt>{l.kind === "panels" ? "Panels laid" : l.kind === "tiles" ? "Tiles laid" : "Pieces laid"}</dt><dd>{l.fullPieces} whole · {l.cutPieces.length} cut</dd></div>}
              <div><dt>To buy</dt><dd><strong>{qty(l.buyQty, l.buyUnit)}</strong>{l.allowance > 0 && <span className="muted"> (incl. {Math.round(l.allowance * 100)}% extra)</span>}</dd></div>
              {l.kind !== "paint" && l.kind !== "trims" && <div><dt>Left over</dt><dd>{l.wasteM2.toFixed(2)} m²</dd></div>}
              <div><dt>Cost</dt><dd>{l.totalPence > 0 ? <>{money(l.totalPence)} <span className="muted">({money(l.unitPricePence)} each)</span></> : <span className="warn-text">no price</span>}</dd></div>
            </dl>
            <ul className="mat-notes">{l.notes.map((n, i) => <li key={i}>{n}</li>)}</ul>
            <div className="wbw-actions">
              {line ? (
                <span className="badge ok"><Icon name="check" size={12} /> In the basket ({qty(line.quantity, l.buyUnit)}){line.followsRoom ? " · follows the room" : ""}</span>
              ) : (
                <button className="btn sm primary" onClick={async () => {
                  try {
                    const p = await api.shopAdd(l.key);
                    await api.basketAddMaterial(projectId, p.id, l.buyQty);
                  } catch (e) { setError(errorText(e)); }
                }}><Icon name="cart" size={14} /> Add to Basket ({qty(l.buyQty, l.buyUnit)})</button>
              )}
              {l.boards.length > 0 && <button className="btn sm" onClick={() => setPlan(l)}>Create Cutting Plan</button>}
            </div>
          </article>
        );
      })}
      {plan && <CuttingPlan line={plan} onClose={() => setPlan(null)} />}
    </div>
  );
}

/** Smart Cut diagram: each panel bought, the strips cut from it, reused offcuts and what's left. */
export function CuttingPlan({ line, onClose }: { line: MaterialLine; onClose: () => void }) {
  const W = 520;
  const reused = line.boards.filter((b) => b.reused).length;
  const pieces = line.boards.reduce((a, b) => a + b.cuts.length, 0);
  return (
    <Modal title={`Cutting plan: ${line.name}`} onClose={onClose} wide>
      <div className="cut-plan">
        <p>
          <strong>{qty(line.boards.length, "panel")}</strong> to buy for {pieces} pieces on {line.surfaces.join(", ")}.
          {reused > 0 ? ` ${reused} panel${reused === 1 ? " is" : "s are"} cut into more than one piece, so their offcuts aren't wasted.` : " No offcut is big enough to use twice."}
        </p>
        <p className="muted small">Each bar is one {Math.round(line.boards[0]?.wMm ?? 0)} mm panel, seen from the front. Coloured blocks are the pieces to cut, labelled with where they go; grey is left over. A 3 mm saw cut is allowed between pieces, and panels are only cut along their length, so the pattern stays upright.</p>
        {line.boards.map((b, i) => (
          <div key={i} className="cut-board">
            <span className="cut-no">Panel {i + 1}</span>
            <svg width={W} height={46} viewBox={`0 0 ${W} 46`} role="img" aria-label={`Panel ${i + 1}: ${b.cuts.map((c) => `${Math.round(c[1])} mm for ${c[2]}`).join(", ")}; ${Math.round(b.leftMm)} mm left`}>
              <rect x={0} y={4} width={W} height={36} fill="#E6E9EE" stroke="#8C98AA" />
              {b.cuts.map((c, k) => (
                <g key={k}>
                  <rect x={(c[0] / b.wMm) * W} y={4} width={(c[1] / b.wMm) * W} height={36} fill={k === 0 ? "#568F72" : "#7FB497"} stroke="#3D6B55" />
                  <text x={(c[0] / b.wMm) * W + 4} y={20} fontSize={11} fill="#fff">{Math.round(c[1])} mm</text>
                  <text x={(c[0] / b.wMm) * W + 4} y={34} fontSize={10} fill="#fff">{c[2].length > 22 ? c[2].slice(0, 21) + "…" : c[2]}</text>
                </g>
              ))}
            </svg>
            <span className="small muted">{b.leftMm > 1 ? `${Math.round(b.leftMm)} mm left` : "nothing left"}{b.reused ? " · offcut reused" : ""}</span>
          </div>
        ))}
      </div>
    </Modal>
  );
}
