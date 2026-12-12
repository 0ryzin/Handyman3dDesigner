import { useEffect, useState } from "react";
import { api, Compatibility, dateText, errorText, money, PricePoint, Product, sizeText } from "../api";
import { roomName, useTaxonomy } from "./hooks";
import { ConfirmDialog } from "./ConfirmDialog";
import { Modal } from "./Modal";
import { ProductImage } from "./ProductImage";
import { useToast } from "./Toast";

export function ProductDetail({ product, onAdd, onAddToRoom, addLabel, onEdit, onDeleted, onClose }: {
  product: Product; onAdd: () => void; onEdit: () => void; onDeleted: () => void; onClose: () => void;
  /** Inside a project: put the product in the room design (separate from the basket). */
  onAddToRoom?: () => void;
  addLabel?: string;
}) {
  const [confirm, setConfirm] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const toast = useToast();
  const rooms = useTaxonomy();
  const [p, setP] = useState(product);
  const [history, setHistory] = useState<PricePoint[]>([]);
  const [newPrice, setNewPrice] = useState("");
  const [compat, setCompat] = useState<Compatibility | null>(null);
  const [pictures, setPictures] = useState(true);
  useEffect(() => { api.priceHistory(p.id).then(setHistory).catch(() => undefined); }, [p]);
  useEffect(() => { api.catalogueCompat(p.id).then(setCompat).catch(() => setCompat(null)); }, [p]);
  useEffect(() => {
    api.listRetailers().then((l) => setPictures(l.find((s) => s.name === p.retailer)?.showPictures ?? true)).catch(() => undefined);
  }, [p.retailer]);

  async function confirmPrice(change: boolean) {
    try {
      const [u] = await api.confirmProducts([p.id], change ? newPrice : null);
      if (u) setP(u);
      setNewPrice("");
      toast("Marked as checked today");
      setError(null);
    } catch (e) { setError(errorText(e)); }
  }

  async function view() {
    try { await api.openUrl(p.productUrl); } catch (e) { setError(errorText(e)); }
  }
  async function remove() {
    try { await api.deleteProduct(p.id); toast(`Removed ${p.name} from the catalogue`); onDeleted(); }
    catch (e) { setError(errorText(e)); setConfirm(false); }
  }
  const rows: [string, string][] = [
    ["Retailer", p.retailer], ["Product code", p.code], ["Category", p.category || "—"],
    ["Size", sizeText(p)], ["Colour", p.colour || "—"], ["Finish", p.finish || "—"],
    ["Material", p.material || "—"],
    ["Suits", p.roomTypes.length ? p.roomTypes.map((r) => roomName(rooms, r)).join(", ") : "Any room"],
    ["Price checked", dateText(p.lastVerified)],
    ...(p.availability ? [["Availability (when added)", p.availability] as [string, string]] : []),
  ];
  return (
    <Modal title={p.name} onClose={onClose} wide>
      <div className="pdetail">
        <div className="pdetail-pic">
          <ProductImage file={p.imageFile} url={p.imageUrl} allowUrl={pictures} size={64} className="big" credit={!p.imageFile && p.imageUrl ? `Picture: ${p.retailer} website` : undefined} />
          {compat && <p className={`small compat ${compat.status}`}>{compat.message}</p>}
          {compat?.notes.map((n, i) => <p key={i} className="muted small">{n}</p>)}
        </div>
        <div className="pdetail-body">
          <p className="big-price">{p.pricePence ? money(p.pricePence) : "No price saved"}</p>
          <p className={`badge ${p.verification === "verified" ? "ok" : "warn"}`}>{p.verification === "verified" ? "Verified" : "Needs checking"}</p>
          {p.flags.length > 0 && <p className="small warn-text">{p.flags.join(" · ")}</p>}
          <p className="muted small">Price as entered on {dateText(p.lastVerified)}. Check the retailer's page for the current price.</p>
          <dl>{rows.map(([k, v]) => <div key={k}><dt>{k}</dt><dd>{v}</dd></div>)}</dl>
          {p.description && <p className="desc">{p.description}</p>}
          {p.sourceNote && <p className="muted small">{p.sourceNote}</p>}
          <div className="recheck-row">
            <button className="btn sm" onClick={() => confirmPrice(false)}>Price is still right — mark checked today</button>
            <input className="input sm" style={{ width: 90 }} inputMode="decimal" placeholder="New £" value={newPrice} onChange={(e) => setNewPrice(e.target.value)} aria-label="New price" />
            <button className="btn sm" disabled={!newPrice.trim()} onClick={() => confirmPrice(true)}>Update price</button>
          </div>
          {history.length > 0 && (
            <details className="history"><summary>Price history ({history.length})</summary>
              <ul>{history.map((h, i) => <li key={i}>{dateText(h.recordedOn)} — {money(h.pricePence)}{h.note ? <span className="muted small"> · {h.note}</span> : null}</li>)}</ul>
            </details>
          )}
          {error && <p className="error">{error}</p>}
          <div className="modal-foot left">
            {onAddToRoom && <button className="btn primary" onClick={onAddToRoom} title="Puts it in the room design so you can position it. It isn't added to the basket.">Add to Room</button>}
            <button className={`btn ${onAddToRoom ? "" : "primary"}`} onClick={onAdd}>{addLabel ?? "Add to Basket"}</button>
            <button className="btn" onClick={view} disabled={!p.productUrl} title={p.productUrl ? "Opens the retailer's page in your web browser" : "No web link saved for this product"}>View Product</button>
            <span className="spacer" />
            <button className="btn sm" onClick={onEdit}>Edit</button>
            <button className="btn sm danger" onClick={() => setConfirm(true)}>Delete</button>
          </div>
        </div>
      </div>
      {confirm && (
        <ConfirmDialog title="Remove this product?" confirmLabel="Remove product" danger onConfirm={remove} onCancel={() => setConfirm(false)}>
          <p><strong>{p.name}</strong> will be removed from the catalogue.</p>
          <p className="muted small">Projects that already have it in their basket keep their copy, with the price and details saved at the time.</p>
        </ConfirmDialog>
      )}
    </Modal>
  );
}
