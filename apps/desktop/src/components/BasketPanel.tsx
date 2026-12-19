import { useEffect, useState } from "react";
import { api, Basket, BASKET_CHANGED, BasketItem, dateText, errorText, FinishingNeed, money, PlacedOnly, Project, sizeText } from "../api";
import { ConfirmDialog } from "./ConfirmDialog";
import { Icon } from "./Icon";
import { ProductImage } from "./ProductImage";
import { AddManualLine, QuoteView } from "./QuoteView";

/** Plain words for where a basket price came from. */
export const PRICE_STATUS: Record<BasketItem["priceStatus"], string> = {
  checked: "Price checked on the retailer's page",
  entered: "Price entered by you",
  unconfirmed: "Price not confirmed",
  none: "No price yet",
};

/** Puts a product that is placed in the room into the basket (at least as many as are placed). */
export async function addPlacedToBasket(projectId: number, p: PlacedOnly): Promise<Basket> {
  const id = p.catalogueId || (p.shopKey ? (await api.shopAdd(p.shopKey)).id : 0);
  if (!id) throw new Error("This product isn't in My Catalogue, so it can't go in the basket.");
  return api.basketEnsure(projectId, id, p.count);
}

/** The project's internal shopping list. It is not connected to any retailer's checkout. */
export function BasketPanel({ project, version, onChanged, onBrowse }: {
  project: Project; version: number; onChanged: (count: number) => void; onBrowse: () => void;
}) {
  const [basket, setBasket] = useState<Basket | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [confirmClear, setConfirmClear] = useState(false);
  const [pricing, setPricing] = useState<{ id: number; text: string } | null>(null);
  const [adding, setAdding] = useState(false);
  const [quote, setQuote] = useState(false);

  useEffect(() => {
    const load = () => api.getBasket(project.id).then((b) => { setBasket(b); onChanged(b.itemCount); }).catch((e) => setError(errorText(e)));
    void load();
    window.addEventListener(BASKET_CHANGED, load);
    return () => window.removeEventListener(BASKET_CHANGED, load);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [project.id, version]);

  async function act(f: () => Promise<Basket>) {
    try { const b = await f(); setBasket(b); onChanged(b.itemCount); setError(null); }
    catch (e) { setError(errorText(e)); }
  }
  async function view(i: BasketItem) {
    try { await api.openUrl(i.productUrl); } catch (e) { setError(errorText(e)); }
  }
  async function savePrice() {
    if (!pricing) return;
    const n = Number(pricing.text.replace(/[£,\s]/g, ""));
    if (!Number.isFinite(n) || n < 0) { setError("Type the price in pounds, for example 149.99."); return; }
    await act(() => api.setBasketPrice(pricing.id, Math.round(n * 100)));
    setPricing(null);
  }

  if (!basket) return <div className="basket"><p className="muted pad">{error ?? "Loading…"}</p></div>;

  const placedOnly = basket.placedOnly.length > 0 && (
    <section className="placed-only">
      <h3>In the room, not in the basket</h3>
      <p className="muted small">These are placed in the room design but aren't in the basket, so they are <strong>not</strong> in the project total yet.</p>
      {basket.placedOnly.map((p) => (
        <div key={`${p.catalogueId}-${p.shopKey}`} className="po-line">
          <span><strong>{p.name}</strong><span className="muted small"> · {p.retailer}{p.code && ` · code ${p.code}`} · {p.count} in the room{p.pricePence > 0 ? ` · ${money(p.pricePence)} each` : " · no price yet"}</span></span>
          <button className="btn sm primary" onClick={() => act(() => addPlacedToBasket(project.id, p))}><Icon name="cart" size={14} /> Add to Basket{p.count > 1 ? ` (${p.count})` : ""}</button>
        </div>
      ))}
      {basket.placedOnly.length > 1 && (
        <button className="btn sm" onClick={() => act(async () => {
          let b = basket;
          for (const p of basket.placedOnly) b = await addPlacedToBasket(project.id, p);
          return b;
        })}>Add all of them to the basket</button>
      )}
    </section>
  );

  if (basket.items.length === 0) {
    return (
      <div className="basket">
        {error && <p className="error pad">{error}</p>}
      <KitchenFinishing project={project} basket={basket} onAdded={(b) => { setBasket(b); onChanged(b.itemCount); }} />
        {placedOnly}
        <div className="empty-state">
          <Icon name="cart" size={48} stroke={1.4} />
          <h2>This project's basket is empty</h2>
          <p className="muted">Choose “Add to Basket” on the products you want to price up. “Add to Room” puts a product in the room design instead; the two are kept separate.</p>
          <button className="btn primary" onClick={onBrowse}>Browse products</button>
          <button className="btn" onClick={() => setAdding(true)}>Add labour or another item</button>
          {adding && <AddManualLine project={project} onDone={() => setAdding(false)} />}
        </div>
      </div>
    );
  }
  return (
    <div className="basket">
      <header className="basket-head">
        <div>
          <h2>Basket</h2>
          <p className="muted small">The project's shopping and quotation list. Prices are the ones saved when each item was added; you buy from the retailers yourself.</p>
        </div>
        <div className="wbw-actions">
          <button className="btn sm primary" onClick={() => setQuote(true)}>Generate Quote</button>
          <button className="btn sm" onClick={() => setAdding((a) => !a)}>Add labour or another item</button>
          <button className="btn sm" onClick={() => setConfirmClear(true)}>Empty basket</button>
        </div>
      </header>
      {adding && <AddManualLine project={project} onDone={() => setAdding(false)} />}
      {quote && <QuoteView project={project} basket={basket} onClose={() => setQuote(false)} />}
      {error && <p className="error pad">{error}</p>}
      {placedOnly}
      <div className="basket-lines">
        {basket.items.map((i) => (
          <div key={i.id} className={`bline ${i.supplied ? "supplied" : ""}`}>
            <ProductImage file={i.imageFile} size={28} className="thumb" />
            <div className="bline-info">
              <strong>{i.name}</strong>
              <span className="muted small">{i.kind === "labour" ? `Labour · ${i.category}` : i.kind === "manual" ? `Typed in by you · ${i.category}` : `${i.retailer} · Code ${i.code} · ${sizeText(i)}`}</span>
              <span className="small">
                {i.priceStatus === "none" ? <span className="warn-text">No price yet</span> : <>{money(i.unitPricePence)} each</>}
                {" · "}<span className={`pstat ${i.priceStatus}`}>{PRICE_STATUS[i.priceStatus]}{i.priceStatus === "checked" && i.priceVerified && ` (${dateText(i.priceVerified)})`}</span>
                {" · "}{pricing?.id === i.id ? (
                  <span className="price-edit">
                    £<input className="input" autoFocus value={pricing.text} inputMode="decimal" aria-label={`Price of ${i.name}`}
                      onChange={(e) => setPricing({ id: i.id, text: e.target.value })}
                      onKeyDown={(e) => { if (e.key === "Enter") void savePrice(); if (e.key === "Escape") setPricing(null); }} />
                    <button className="btn sm primary" onClick={() => void savePrice()}>Save</button>
                    <button className="btn sm" onClick={() => setPricing(null)}>Cancel</button>
                  </span>
                ) : <button className="link" onClick={() => setPricing({ id: i.id, text: i.unitPricePence ? (i.unitPricePence / 100).toFixed(2) : "" })}>{i.priceStatus === "none" ? "Enter price" : "Change price"}</button>}
              </span>
              {i.followsRoom && <span className="small ok">Quantity follows the room's measurements (changing it here stops that)</span>}
              {i.kind === "product" && <span className="muted small">{i.followsRoom ? "Floor or wall material" : i.placed > 0 ? `${i.placed} placed in the room` : "Not placed in the room"}{i.placed > i.quantity && <span className="warn-text"> · the room has more than the basket</span>}</span>}
              {i.productId == null && i.kind === "product" && <span className="small warn-text">No longer in the catalogue. This is your saved copy.</span>}
              {i.priceChanged && i.currentPricePence != null && (
                <span className="small warn-text">
                  The catalogue price is now {money(i.currentPricePence)}.{" "}
                  <button className="link" onClick={() => act(() => api.refreshBasketPrice(i.id))}>Use the new price</button>
                </span>
              )}
              <span className="small bline-tools">
                <label className="check"><input type="checkbox" checked={i.supplied} onChange={(e) => act(() => api.setBasketSupplied(i.id, e.target.checked))} /> Bought or supplied</label>
                {i.productUrl && <button className="link small" onClick={() => view(i)}>View Product</button>}
              </span>
            </div>
            <div className="qty">
              <button className="icon-btn" aria-label="Decrease quantity" disabled={i.quantity <= 1} onClick={() => act(() => api.setBasketQuantity(i.id, i.quantity - 1))}>−</button>
              <input aria-label={`Quantity of ${i.name}`} value={i.quantity} inputMode="numeric"
                onChange={(e) => { const n = Math.round(Number(e.target.value)); if (n >= 1 && n <= 9999) void act(() => api.setBasketQuantity(i.id, n)); }} />
              <button className="icon-btn" aria-label="Increase quantity" disabled={i.quantity >= 9999} onClick={() => act(() => api.setBasketQuantity(i.id, i.quantity + 1))}>+</button>
            </div>
            <strong className="line-total">{money(i.lineTotalPence)}</strong>
            <button className="icon-btn" aria-label={`Remove ${i.name}`} title="Remove from the basket (it stays in the room)" onClick={() => act(() => api.removeBasketItem(i.id))}><Icon name="trash" size={18} /></button>
          </div>
        ))}
      </div>
      <footer className="basket-total">
        <span>{basket.itemCount} {basket.itemCount === 1 ? "item" : "items"}</span>
        <span className="total"><small>Project total{basket.labourPence > 0 ? " (materials and labour)" : " (materials)"}</small>{money(basket.totalPence)}</span>
      </footer>
      <div className="price-split small">
        {basket.toBuyPence !== basket.totalPence && <span>Still to buy: <strong>{money(basket.toBuyPence)}</strong></span>}
        {basket.checkedPence > 0 && <span className="pstat checked">Checked on retailer pages: {money(basket.checkedPence)}</span>}
        {basket.enteredPence > 0 && <span className="pstat entered">Entered by you: {money(basket.enteredPence)}</span>}
        {basket.unconfirmedPence > 0 && <span className="pstat unconfirmed">Not confirmed: {money(basket.unconfirmedPence)}</span>}
        {basket.unpricedLines > 0 && <span className="warn-text">{basket.unpricedLines} {basket.unpricedLines === 1 ? "item has" : "items have"} no price yet and {basket.unpricedLines === 1 ? "isn't" : "aren't"} in the total</span>}
      </div>
      <p className="muted small pad">Retailer prices are as the retailers show them (normally including VAT). Labour is a separate line; VAT on labour is only added if you choose it on the quote.</p>
      {confirmClear && (
        <ConfirmDialog title="Empty this basket?" confirmLabel="Empty basket" danger onCancel={() => setConfirmClear(false)}
          onConfirm={() => { setConfirmClear(false); void act(() => api.clearBasket(project.id)); }}>
          <p>All {basket.itemCount} items will be removed from this project's basket. The products stay in the catalogue and anything placed in the room stays there.</p>
        </ConfirmDialog>
      )}
    </div>
  );
}

/**
 * Kitchen finishing: what the placed kitchen units need (plinth, cornice, pelmet, end panels,
 * fillers) and the real products that match their range and colour, with how many to buy. Shown
 * only for projects with kitchen units.
 */
function KitchenFinishing({ project, basket, onAdded }: { project: Project; basket: Basket; onAdded: (b: Basket) => void }) {
  const [needs, setNeeds] = useState<FinishingNeed[] | null>(null);
  const [err, setErr] = useState<string | null>(null);
  useEffect(() => { api.kitchenFinishing(project.id).then(setNeeds).catch(() => setNeeds([])); }, [project.id, basket.itemCount]);
  if (!needs || needs.length === 0) return null;
  const inBasket = (name: string) => basket.items.find((i) => i.name === name);
  return (
    <section className="placed-only">
      <h3>Kitchen finishing</h3>
      <p className="muted small">Worked out from where the units stand. Lengths allow 5% for cuts. Products are offered only where one of the same retailer matches the units' range or colour.</p>
      {needs.map((n) => (
        <div key={n.label} className="finishing-need">
          <p className="small"><b>{n.label}</b> · {n.detail}</p>
          {n.matches.length === 0
            ? <p className="small muted">No matching product in the catalogue: choose one from the retailer and add it by hand.</p>
            : <ul className="plain-list small">{n.matches.map((m) => {
                const have = inBasket(m.name);
                return (
                  <li key={m.key}>
                    {m.quantity} × {m.name}{m.pricePence ? ` (£${(m.pricePence / 100).toFixed(2)} each)` : ""} <span className="muted">— {m.why}</span>{" "}
                    {have && have.quantity >= m.quantity
                      ? <span className="badge ok">In the basket</span>
                      : <button className="btn sm" onClick={() => api.kitchenFinishingAdd(project.id, m.key, m.quantity).then(onAdded).catch((e) => setErr(errorText(e)))}>{have ? `Make it ${m.quantity}` : "Add to basket"}</button>}
                  </li>
                );
              })}</ul>}
        </div>
      ))}
      {err && <p className="error small">{err}</p>}
    </section>
  );
}
