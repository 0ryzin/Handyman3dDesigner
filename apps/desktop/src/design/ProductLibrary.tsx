import { useEffect, useMemo, useState } from "react";
import { api, LibraryProduct, money, ProductConfig, Supplier } from "../api";
import { ProductImage } from "../components/ProductImage";
import { Icon } from "../components/Icon";
import { ModelThumb } from "../components/ModelThumb";
import { KINDS, kindInfo } from "./products";
import { productFinishKey, swatchImage } from "./finishes";

const ROOMS: [string, string][] = [["kitchen", "Kitchen"], ["bathroom", "Bathroom"], ["bedroom", "Bedroom"], ["flooring", "Floors & walls"], ["all", "All"]];

/**
 * The designer's product library: every built-in product and everything in My Catalogue (once
 * each), by room and category. Clicking a product opens its options (it is never placed by the
 * click); dragging it into the room places it there. Shop is not needed to see them.
 */
export function ProductLibrary({ defaults, roomType, version, onOpen, onDragStart, onDragEnd, onShop, onSurface }: {
  /** A floor or wall product was chosen (apply it to the room's surfaces). */
  onSurface: (p: LibraryProduct) => void;
  defaults: ProductConfig[];
  roomType: string;
  /** Bumped when products may have been added elsewhere (reloads the list). */
  version: number;
  onOpen: (c: ProductConfig) => void;
  onDragStart: (c: ProductConfig) => void;
  onDragEnd: () => void;
  onShop: () => void;
}) {
  const [all, setAll] = useState<LibraryProduct[] | null>(null);
  const [suppliers, setSuppliers] = useState<Supplier[]>([]);
  const [room, setRoom] = useState(ROOMS.some(([r]) => r === roomType) ? roomType : "all");
  const [category, setCategory] = useState<string | null>(null);
  const [q, setQ] = useState("");
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    api.productLibrary().then(setAll).catch((e) => { setAll([]); setError(String(e)); });
    api.listRetailers().then(setSuppliers).catch(() => undefined);
  }, [version]);
  const pictures = (r: string) => suppliers.find((s) => s.name === r)?.showPictures ?? true;
  const inRoom = (all ?? []).filter((p) => room === "all" || p.room === room);
  const cats = Array.from(new Set(inRoom.map((p) => p.category).filter(Boolean)));
  const shown = useMemo(() => {
    const t = q.trim().toLowerCase();
    return inRoom
      .filter((p) => (!category || p.category === category) && (!t || `${p.name} ${p.retailer} ${p.code} ${p.colour}`.toLowerCase().includes(t)))
      .sort((a, b) => Number(b.fit === "generated") - Number(a.fit === "generated") || a.name.localeCompare(b.name));
  }, [all, room, category, q]); // eslint-disable-line react-hooks/exhaustive-deps

  return (
    <div className="library">
      <div className="seg sm lib-rooms" role="tablist" aria-label="Room">
        {ROOMS.map(([id, label]) => (
          <button key={id} role="tab" aria-selected={room === id} className={room === id ? "on" : ""} onClick={() => { setRoom(id); setCategory(null); }}>{label}</button>
        ))}
      </div>
      <input className="input sm" placeholder="Search products" value={q} onChange={(e) => setQ(e.target.value)} aria-label="Search products" />
      <div className="chips lib-cats">
        <button className={`chip ${!category ? "on" : ""}`} onClick={() => setCategory(null)}>All</button>
        {cats.map((c) => <button key={c} className={`chip ${category === c ? "on" : ""}`} onClick={() => setCategory(c)}>{c}</button>)}
      </div>
      {error && <p className="problem small">{error}</p>}
      {all === null ? <p className="muted small">Loading products…</p> : shown.length === 0 ? <p className="muted small">No products here yet.</p> : (
        <div className="lib-real">
          {shown.map((p) => {
            const k = kindInfo(p.kind);
            if (p.fit === "surface") {
              const src = swatchImage(productFinishKey(p.shopKey));
              return (
                <button key={p.id} className="lib-real-card" onClick={() => onSurface(p)} title={`Apply ${p.name} to the floor or walls`}>
                  <span className="lib-icon">{src && <img src={src} alt="" style={{ width: 44, height: 44, borderRadius: 8 }} />}</span>
                  <span className="lib-real-text">
                    <strong>{p.name}</strong>
                    <span className="muted small">{p.retailer} · {p.category} · {p.widthMm} × {p.depthMm} mm{p.pricePence ? ` · ${money(p.pricePence)}` : ""}</span>
                    <span className="small ok-text">Click to put it on the floor or walls</span>
                  </span>
                </button>
              );
            }
            const ok = p.fit === "generated" && p.config;
            return (
              <button key={p.id} className={`lib-real-card ${ok ? "" : "disabled"}`} draggable={!!ok} disabled={!ok}
                title={ok ? `${p.name} (${p.retailer} ${p.code})` : p.fitMessage}
                onClick={() => ok && onOpen(p.config!)}
                onDragStart={(e) => {
                  if (!ok) return;
                  e.dataTransfer.setData("application/x-h3d-product", p.config!.kind);
                  e.dataTransfer.effectAllowed = "copy";
                  onDragStart(p.config!);
                }}
                onDragEnd={onDragEnd}>
                {p.imageUrl || p.imageFile
                  ? <ProductImage file={p.imageFile} url={p.imageUrl} allowUrl={pictures(p.retailer)} size={22} className="thumb" />
                  : p.config ? <ModelThumb config={p.config} className="thumb" />
                  : <span className="lib-icon">{k && <svg viewBox="0 0 100 100" aria-hidden="true"><path d={k.icon} /></svg>}</span>}
                <span className="lib-real-text">
                  <strong>{p.name}</strong>
                  <span className="muted small">{p.retailer} · {p.widthMm || "?"}×{p.heightMm || "?"}×{p.depthMm || "?"} mm{p.pricePence ? ` · ${money(p.pricePence)}` : ""}</span>
                  {!ok && <span className="small warn-text">{p.fitMessage}</span>}
                  {p.catalogueId && <span className="small ok-text">In My Catalogue</span>}
                </span>
              </button>
            );
          })}
        </div>
      )}
      <div className="lib-shop-row">
        <button className="btn" onClick={onShop}><Icon name="shop" size={16} /> Open the Shop view</button>
      </div>
      {(["kitchen", "bathroom", "bedroom"] as const).filter((r) => (room === "all" && false) || r === room).map((r) => (
        <div key={r}>
          <h4 className="lib-group">Make your own ({r})</h4>
          <div className="lib-grid">
            {KINDS.filter((k) => k.room === r).map((k) => {
              const base = defaults.find((d) => d.kind === k.kind);
              if (!base) return null;
              return (
                <button key={k.kind} className="lib-card" draggable title={k.blurb}
                  onClick={() => onOpen(base)}
                  onDragStart={(e) => {
                    e.dataTransfer.setData("application/x-h3d-product", k.kind);
                    e.dataTransfer.effectAllowed = "copy";
                    onDragStart(base);
                  }}
                  onDragEnd={onDragEnd}>
                  <svg viewBox="0 0 100 100" aria-hidden="true"><path d={k.icon} /></svg>
                  <strong>{k.name}</strong>
                  <span className="muted small">{k.blurb}</span>
                </button>
              );
            })}
          </div>
        </div>
      ))}
    </div>
  );
}
