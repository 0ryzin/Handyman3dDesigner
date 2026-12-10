import { useEffect, useState } from "react";
import { api, Basket, BasketItem, dateText, errorText, money, Project, sizeText } from "../api";
import { ConfirmDialog } from "./ConfirmDialog";
import { Icon } from "./Icon";
import { ProductImage } from "./ProductImage";

/** The project's internal shopping list. It is not connected to any retailer's checkout. */
export function BasketPanel({ project, version, onChanged, onBrowse }: {
  project: Project; version: number; onChanged: (count: number) => void; onBrowse: () => void;
}) {
  const [basket, setBasket] = useState<Basket | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [confirmClear, setConfirmClear] = useState(false);

  useEffect(() => {
    api.getBasket(project.id).then((b) => { setBasket(b); onChanged(b.itemCount); }).catch((e) => setError(errorText(e)));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [project.id, version]);

  async function act(f: () => Promise<Basket>) {
    try { const b = await f(); setBasket(b); onChanged(b.itemCount); setError(null); }
    catch (e) { setError(errorText(e)); }
  }
  async function view(i: BasketItem) {
    try { await api.openUrl(i.productUrl); } catch (e) { setError(errorText(e)); }
  }

  if (!basket) return <div className="basket"><p className="muted pad">{error ?? "Loading…"}</p></div>;
  if (basket.items.length === 0) {
    return (
      <div className="basket">
        <div className="empty-state">
          <Icon name="cart" size={48} stroke={1.4} />
          <h2>This project's basket is empty</h2>
          <p className="muted">Browse the catalogue on the left and choose “Add to Project” on the products you want to price up.</p>
          <button className="btn primary" onClick={onBrowse}>Browse products</button>
        </div>
      </div>
    );
  }
  return (
    <div className="basket">
      <header className="basket-head">
        <div>
          <h2>Basket</h2>
          <p className="muted small">A list for this project only. Prices are the ones saved when each item was added; you buy from the retailers yourself.</p>
        </div>
        <button className="btn sm" onClick={() => setConfirmClear(true)}>Empty basket</button>
      </header>
      {error && <p className="error pad">{error}</p>}
      <div className="basket-lines">
        {basket.items.map((i) => (
          <div key={i.id} className="bline">
            <ProductImage file={i.imageFile} size={28} className="thumb" />
            <div className="bline-info">
              <strong>{i.name}</strong>
              <span className="muted small">{i.retailer} · Code {i.code} · {sizeText(i)}</span>
              <span className="muted small">{money(i.unitPricePence)} each{i.priceVerified && ` · price checked ${dateText(i.priceVerified)}`}</span>
              {i.productId == null && <span className="small warn-text">No longer in the catalogue. This is your saved copy.</span>}
              {i.priceChanged && i.currentPricePence != null && (
                <span className="small warn-text">
                  The catalogue price is now {money(i.currentPricePence)}.{" "}
                  <button className="link" onClick={() => act(() => api.refreshBasketPrice(i.id))}>Use the new price</button>
                </span>
              )}
              {i.productUrl && <button className="link small left" onClick={() => view(i)}>View Product</button>}
            </div>
            <div className="qty">
              <button className="icon-btn" aria-label="Decrease quantity" disabled={i.quantity <= 1} onClick={() => act(() => api.setBasketQuantity(i.id, i.quantity - 1))}>−</button>
              <input aria-label={`Quantity of ${i.name}`} value={i.quantity} inputMode="numeric"
                onChange={(e) => { const n = Math.round(Number(e.target.value)); if (n >= 1 && n <= 9999) void act(() => api.setBasketQuantity(i.id, n)); }} />
              <button className="icon-btn" aria-label="Increase quantity" disabled={i.quantity >= 9999} onClick={() => act(() => api.setBasketQuantity(i.id, i.quantity + 1))}>+</button>
            </div>
            <strong className="line-total">{money(i.lineTotalPence)}</strong>
            <button className="icon-btn" aria-label={`Remove ${i.name}`} title="Remove" onClick={() => act(() => api.removeBasketItem(i.id))}><Icon name="trash" size={18} /></button>
          </div>
        ))}
      </div>
      <footer className="basket-total">
        <span>{basket.itemCount} {basket.itemCount === 1 ? "item" : "items"}</span>
        <span className="total"><small>Materials total</small>{money(basket.totalPence)}</span>
      </footer>
      <p className="muted small pad">Retailer prices already include VAT where the retailer shows them that way. Labour is not included here and will be costed separately.</p>
      {confirmClear && (
        <ConfirmDialog title="Empty this basket?" confirmLabel="Empty basket" danger onCancel={() => setConfirmClear(false)}
          onConfirm={() => { setConfirmClear(false); void act(() => api.clearBasket(project.id)); }}>
          <p>All {basket.itemCount} items will be removed from this project's basket. The products stay in the catalogue.</p>
        </ConfirmDialog>
      )}
    </div>
  );
}
