import { useState } from "react";
import { api, Basket, BASKET_CHANGED, BasketItem, dateText, errorText, money, Project, roomLabel } from "../api";

/** The VAT rate added to labour on this project's quote ("" = none). Kept on this computer. */
export function labourVat(projectId: number): number {
  try { const v = Number(localStorage.getItem(`h3d-quote-vat-${projectId}`) ?? ""); return Number.isFinite(v) && v > 0 ? v : 0; } catch { return 0; }
}
import { Modal } from "./Modal";
import { PRICE_STATUS } from "./BasketPanel";

/** A form to add labour or another item that isn't in the catalogue (e.g. a Howdens trade price). */
export function AddManualLine({ project, onDone }: { project: Project; onDone: () => void }) {
  const [kind, setKind] = useState<"labour" | "manual">("labour");
  const [name, setName] = useState("");
  const [category, setCategory] = useState("");
  const [price, setPrice] = useState("");
  const [qty, setQty] = useState("1");
  const [error, setError] = useState<string | null>(null);
  async function add() {
    const p = Number(price.replace(/[£,\s]/g, ""));
    const q = Math.round(Number(qty));
    if (!Number.isFinite(p) || p < 0) { setError("Type the price in pounds, for example 350 or 149.99."); return; }
    if (!(q >= 1)) { setError("The quantity must be 1 or more."); return; }
    try { await api.basketAddManual(project.id, kind, name, category, Math.round(p * 100), q); onDone(); }
    catch (e) { setError(errorText(e)); }
  }
  return (
    <div className="manual-line form">
      <div className="seg" role="radiogroup" aria-label="What to add">
        <button role="radio" aria-checked={kind === "labour"} className={kind === "labour" ? "on" : ""} onClick={() => setKind("labour")}>Labour</button>
        <button role="radio" aria-checked={kind === "manual"} className={kind === "manual" ? "on" : ""} onClick={() => setKind("manual")}>Other item or material</button>
      </div>
      <label>Description<input className="input" value={name} onChange={(e) => setName(e.target.value)} placeholder={kind === "labour" ? "Fitting the bathroom suite" : "Howdens trade doors, 4 off"} /></label>
      <label>Category <span className="muted small">(optional, for the quote's subtotals)</span><input className="input" value={category} onChange={(e) => setCategory(e.target.value)} placeholder={kind === "labour" ? "Labour" : "Doors"} /></label>
      <div className="row2">
        <label>Price each (£)<input className="input" value={price} inputMode="decimal" onChange={(e) => setPrice(e.target.value)} /></label>
        <label>Quantity<input className="input" value={qty} inputMode="numeric" onChange={(e) => setQty(e.target.value)} /></label>
      </div>
      {error && <p className="problem small">{error}</p>}
      <button className="btn primary sm" onClick={add}>Add to Basket</button>
    </div>
  );
}

function groupBy(items: BasketItem[]) {
  const m = new Map<string, BasketItem[]>();
  for (const i of items) {
    const k = i.kind === "labour" ? "Labour" : i.category || "Other items";
    m.set(k, [...(m.get(k) ?? []), i]);
  }
  return [...m.entries()].sort((a, b) => (a[0] === "Labour" ? 1 : b[0] === "Labour" ? -1 : a[0].localeCompare(b[0])));
}

/**
 * The quotation: every basket line with its retailer, code, quantity, unit and line price, grouped
 * by category with subtotals, materials and labour separately, then the total. It is built from
 * the same basket as the running total, so the two always agree. VAT is never assumed: retailer
 * prices are shown as the retailer gives them, and VAT on labour is added only if chosen here.
 */
export function QuoteView({ project, basket, onClose }: { project: Project; basket: Basket; onClose: () => void }) {
  const key = `h3d-quote-vat-${project.id}`;
  const [vat, setVat] = useState<string>(() => { try { return localStorage.getItem(key) ?? ""; } catch { return ""; } });
  const rate = Number(vat);
  const vatOn = vat !== "" && Number.isFinite(rate) && rate > 0;
  const labourVat = vatOn ? Math.round(basket.labourPence * rate / 100) : 0;
  const total = basket.totalPence + labourVat;
  const today = new Date().toISOString().slice(0, 10);
  const groups = groupBy(basket.items);
  return (
    <Modal title="Quote" onClose={onClose} huge>
      <div className="quote" id="quote-print">
        <header className="q-head">
          <div>
            <h2>Quote: {project.name}</h2>
            <p>For {project.customerName} · {roomLabel(project.roomType)} · {dateText(today)}</p>
          </div>
          <div className="q-total"><small>Total</small><strong>{money(total)}</strong></div>
        </header>
        {groups.map(([cat, items]) => (
          <section key={cat}>
            <h3>{cat}</h3>
            <table className="q-table">
              <thead><tr><th>Item</th><th>Supplier</th><th>Code</th><th className="num">Qty</th><th className="num">Each</th><th className="num">Total</th><th>Price</th></tr></thead>
              <tbody>
                {items.map((i) => (
                  <tr key={i.id}>
                    <td>{i.name}{i.supplied && <span className="muted small"> (bought or supplied)</span>}</td>
                    <td>{i.retailer || "—"}</td>
                    <td>{i.code || "—"}</td>
                    <td className="num">{i.quantity}</td>
                    <td className="num">{i.unitPricePence ? money(i.unitPricePence) : "—"}</td>
                    <td className="num">{i.lineTotalPence ? money(i.lineTotalPence) : "—"}</td>
                    <td className="small">{PRICE_STATUS[i.priceStatus]}{i.priceStatus === "checked" && i.priceVerified ? ` ${dateText(i.priceVerified)}` : ""}</td>
                  </tr>
                ))}
              </tbody>
              <tfoot><tr><td colSpan={5}>Subtotal: {cat}</td><td className="num">{money(items.reduce((a, i) => a + i.lineTotalPence, 0))}</td><td /></tr></tfoot>
            </table>
          </section>
        ))}
        <table className="q-sum">
          <tbody>
            <tr><td>Materials and products</td><td className="num">{money(basket.materialsPence)}</td></tr>
            <tr><td>Labour</td><td className="num">{money(basket.labourPence)}</td></tr>
            {vatOn && <tr><td>VAT on labour at {rate}%</td><td className="num">{money(labourVat)}</td></tr>}
            <tr className="q-grand"><td>Total</td><td className="num">{money(total)}</td></tr>
          </tbody>
        </table>
        <p className="small muted">Retailer prices are shown as the retailers give them (UK retail prices normally include VAT). {vatOn ? `VAT at ${rate}% is added to labour.` : "No VAT has been added to labour."}
          {basket.unpricedLines > 0 && ` ${basket.unpricedLines} item${basket.unpricedLines === 1 ? " has" : "s have"} no price yet and ${basket.unpricedLines === 1 ? "isn't" : "aren't"} included.`}
          {basket.unconfirmedPence > 0 && ` ${money(basket.unconfirmedPence)} of the prices are not confirmed: check them before sending.`}
          {basket.placedOnly.length > 0 && ` ${basket.placedOnly.length} product${basket.placedOnly.length === 1 ? " placed in the room is" : "s placed in the room are"} not in the basket and not in this quote.`}
        </p>
      </div>
      <div className="q-tools">
        <label className="small">VAT on labour:&nbsp;
          <select className="input" value={vat} onChange={(e) => { setVat(e.target.value); try { localStorage.setItem(key, e.target.value); } catch { /* not kept */ } window.dispatchEvent(new Event(BASKET_CHANGED)); }}>
            <option value="">Don't add VAT</option>
            <option value="20">20%</option>
            <option value="5">5%</option>
          </select>
        </label>
        <button className="btn primary" onClick={() => window.print()}>Print or save as PDF</button>
      </div>
    </Modal>
  );
}
