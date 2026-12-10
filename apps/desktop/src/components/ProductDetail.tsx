import { useState } from "react";
import { api, dateText, errorText, money, Product, roomLabel, sizeText } from "../api";
import { ConfirmDialog } from "./ConfirmDialog";
import { Modal } from "./Modal";
import { ProductImage } from "./ProductImage";
import { useToast } from "./Toast";

export function ProductDetail({ product, onAdd, onEdit, onDeleted, onClose }: {
  product: Product; onAdd: () => void; onEdit: () => void; onDeleted: () => void; onClose: () => void;
}) {
  const [confirm, setConfirm] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const toast = useToast();

  async function view() {
    try { await api.openUrl(product.productUrl); } catch (e) { setError(errorText(e)); }
  }
  async function remove() {
    try { await api.deleteProduct(product.id); toast(`Removed ${product.name} from the catalogue`); onDeleted(); }
    catch (e) { setError(errorText(e)); setConfirm(false); }
  }
  const rows: [string, string][] = [
    ["Retailer", product.retailer], ["Product code", product.code], ["Category", product.category || "—"],
    ["Size", sizeText(product)], ["Colour", product.colour || "—"], ["Finish", product.finish || "—"],
    ["Suits", product.roomTypes.length ? product.roomTypes.map(roomLabel).join(", ") : "Any room"],
    ["Price checked", dateText(product.lastVerified)],
  ];
  return (
    <Modal title={product.name} onClose={onClose} wide>
      <div className="pdetail">
        <ProductImage file={product.imageFile} size={64} className="big" />
        <div className="pdetail-body">
          <p className="big-price">{money(product.pricePence)}</p>
          <p className="muted small">Price as entered on {dateText(product.lastVerified)}. Check the retailer's page for the current price.</p>
          <dl>{rows.map(([k, v]) => <div key={k}><dt>{k}</dt><dd>{v}</dd></div>)}</dl>
          {product.description && <p className="desc">{product.description}</p>}
          {error && <p className="error">{error}</p>}
          <div className="modal-foot left">
            <button className="btn primary" onClick={onAdd}>Add to Project</button>
            <button className="btn" onClick={view} disabled={!product.productUrl} title={product.productUrl ? "Opens the retailer's page in your web browser" : "No web link saved for this product"}>View Product</button>
            <span className="spacer" />
            <button className="btn sm" onClick={onEdit}>Edit</button>
            <button className="btn sm danger" onClick={() => setConfirm(true)}>Delete</button>
          </div>
        </div>
      </div>
      {confirm && (
        <ConfirmDialog title="Remove this product?" confirmLabel="Remove product" danger onConfirm={remove} onCancel={() => setConfirm(false)}>
          <p><strong>{product.name}</strong> will be removed from the catalogue.</p>
          <p className="muted small">Projects that already have it in their basket keep their copy, with the price and details saved at the time.</p>
        </ConfirmDialog>
      )}
    </Modal>
  );
}
