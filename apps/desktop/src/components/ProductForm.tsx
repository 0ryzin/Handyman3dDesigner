import { useState } from "react";
import { api, errorText, Product, ProductInput, RETAILERS, ROOM_TYPES, RoomType } from "../api";
import { Modal } from "./Modal";
import { ProductImage } from "./ProductImage";

function blank(retailer: string): ProductInput {
  return {
    retailer, category: "", name: "", code: "", description: "", widthMm: 0, heightMm: 0, depthMm: 0, price: "",
    imageFile: "", productUrl: "", colour: "", finish: "", lastVerified: "", modelRef: "", roomTypes: [],
  };
}

function fromProduct(p: Product): ProductInput {
  return {
    id: p.id, retailer: p.retailer, category: p.category, name: p.name, code: p.code, description: p.description,
    widthMm: p.widthMm, heightMm: p.heightMm, depthMm: p.depthMm,
    price: `${Math.floor(p.pricePence / 100)}.${String(p.pricePence % 100).padStart(2, "0")}`,
    imageFile: p.imageFile, productUrl: p.productUrl, colour: p.colour, finish: p.finish,
    lastVerified: p.lastVerified, modelRef: p.modelRef, roomTypes: p.roomTypes,
  };
}

/** Add a product by hand, or edit one. Sizes are typed in millimetres. */
export function ProductForm({ product, defaultRetailer, onSaved, onClose }: {
  product?: Product; defaultRetailer?: string; onSaved: (p: Product) => void; onClose: () => void;
}) {
  const [f, setF] = useState<ProductInput>(product ? fromProduct(product) : blank(defaultRetailer || ""));
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const set = <K extends keyof ProductInput>(k: K, v: ProductInput[K]) => setF((x) => ({ ...x, [k]: v }));
  const num = (v: string) => Math.max(0, Math.round(Number(v) || 0));
  const toggleRoom = (r: RoomType) =>
    set("roomTypes", f.roomTypes.includes(r) ? f.roomTypes.filter((x) => x !== r) : [...f.roomTypes, r]);

  async function choosePhoto() {
    try { const n = await api.pickPhoto(); if (n) set("imageFile", n); setError(null); }
    catch (e) { setError(errorText(e)); }
  }
  async function save() {
    setBusy(true);
    try { onSaved(await api.saveProduct(f)); }
    catch (e) { setError(errorText(e)); }
    finally { setBusy(false); }
  }

  return (
    <Modal title={product ? "Edit product" : "Add a product"} onClose={onClose} wide>
      <form className="form pform" onSubmit={(e) => { e.preventDefault(); void save(); }}>
        <div className="photo-pick">
          <ProductImage file={f.imageFile} size={44} />
          <div className="photo-actions">
            <button type="button" className="btn sm" onClick={choosePhoto}>{f.imageFile ? "Change photo" : "Choose photo…"}</button>
            {f.imageFile && <button type="button" className="btn sm" onClick={() => set("imageFile", "")}>Remove photo</button>}
            <span className="muted small">A picture saved on this computer (JPG, PNG or WebP).</span>
          </div>
        </div>
        <div className="grid2">
          <label>Retailer
            <select className="input" value={f.retailer} onChange={(e) => set("retailer", e.target.value)}>
              <option value="">Choose…</option>
              {RETAILERS.map((r) => <option key={r}>{r}</option>)}
            </select>
          </label>
          <label>Category
            <input className="input" value={f.category} placeholder="e.g. Base units" onChange={(e) => set("category", e.target.value)} />
          </label>
        </div>
        <label>Product name
          <input className="input" value={f.name} onChange={(e) => set("name", e.target.value)} autoFocus={!product} />
        </label>
        <div className="grid2">
          <label>Product code / SKU
            <input className="input" value={f.code} onChange={(e) => set("code", e.target.value)} />
          </label>
          <label>Price (£, including VAT as shown by the retailer)
            <input className="input" inputMode="decimal" value={f.price} placeholder="129.99" onChange={(e) => set("price", e.target.value)} />
          </label>
        </div>
        <div className="grid3">
          <label>Width (mm)<input className="input" inputMode="numeric" value={f.widthMm || ""} onChange={(e) => set("widthMm", num(e.target.value))} /></label>
          <label>Height (mm)<input className="input" inputMode="numeric" value={f.heightMm || ""} onChange={(e) => set("heightMm", num(e.target.value))} /></label>
          <label>Depth (mm)<input className="input" inputMode="numeric" value={f.depthMm || ""} onChange={(e) => set("depthMm", num(e.target.value))} /></label>
        </div>
        <label>Product link (the retailer's page)
          <input className="input" value={f.productUrl} placeholder="https://…" onChange={(e) => set("productUrl", e.target.value)} />
        </label>
        <div className="grid3">
          <label>Colour<input className="input" value={f.colour} onChange={(e) => set("colour", e.target.value)} /></label>
          <label>Finish<input className="input" value={f.finish} onChange={(e) => set("finish", e.target.value)} /></label>
          <label>Price last checked
            <input className="input" type="date" value={f.lastVerified} onChange={(e) => set("lastVerified", e.target.value)} />
          </label>
        </div>
        <label>Description
          <textarea className="input" rows={3} value={f.description} onChange={(e) => set("description", e.target.value)} />
        </label>
        <fieldset className="rooms">
          <legend>Suits these rooms <span className="muted small">(leave empty for any room)</span></legend>
          {ROOM_TYPES.map((r) => (
            <label key={r.id} className="check">
              <input type="checkbox" checked={f.roomTypes.includes(r.id)} onChange={() => toggleRoom(r.id)} />{r.label}
            </label>
          ))}
        </fieldset>
        <label>3D model reference <span className="muted small">(optional, for later builds)</span>
          <input className="input" value={f.modelRef} onChange={(e) => set("modelRef", e.target.value)} />
        </label>
        {error && <p className="error">{error}</p>}
        <footer className="modal-foot">
          <button type="button" className="btn" onClick={onClose}>Cancel</button>
          <button type="submit" className="btn primary" disabled={busy}>{product ? "Save changes" : "Add product"}</button>
        </footer>
      </form>
    </Modal>
  );
}
