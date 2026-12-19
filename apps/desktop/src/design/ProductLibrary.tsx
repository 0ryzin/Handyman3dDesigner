import { useEffect, useMemo, useState } from "react";
import { api, LibraryProduct, money, ProductConfig, Supplier } from "../api";
import { ProductImage } from "../components/ProductImage";
import { Icon } from "../components/Icon";
import { ModelThumb } from "../components/ModelThumb";
import { useTaxonomy } from "../components/hooks";
import { applyFilter, categoriesOf, checkedText, groupVersions, retailersOf, subcategoriesOf } from "../components/productFilters";
import { KINDS, kindInfo } from "./products";
import { productFinishKey, swatchImage } from "./finishes";

const ROOMS: [string, string][] = [["kitchen", "Kitchen"], ["bathroom", "Bathroom"], ["bedroom", "Bedroom"], ["flooring", "Floors and paint"], ["general", "Lighting"], ["all", "Every room"]];

/**
 * The designer's product library: every built-in product and everything in My Catalogue (once
 * each), sorted into room, category and subcategory the same way as the Shop, with a retailer
 * filter and search. Versions of one product (sizes, colours) share one card with a choice of
 * version. Clicking a product opens its options (it is never placed by the click); dragging it
 * into the room places it there.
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
  const [sub, setSub] = useState<string | null>(null);
  const [retailer, setRetailer] = useState<string | null>(null);
  const [chosen, setChosen] = useState<Record<string, string>>({});
  const [q, setQ] = useState("");
  const taxonomy = useTaxonomy();
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    api.productLibrary().then(setAll).catch((e) => { setAll([]); setError(String(e)); });
    api.listRetailers().then(setSuppliers).catch(() => undefined);
  }, [version]);
  const pictures = (r: string) => suppliers.find((s) => s.name === r)?.showPictures ?? true;
  const inRoom = (all ?? []).filter((p) => room === "all" || p.room === room);
  const order = room === "all" ? taxonomy.flatMap((t) => t.categories) : taxonomy.find((t) => t.id === room)?.categories ?? [];
  const cats = categoriesOf(inRoom, order);
  const subs = subcategoriesOf(inRoom, category);
  const retailers = retailersOf(inRoom);
  // A search looks through every room when nothing is found in this one (e.g. a paint or a light
  // searched for from a bathroom), so the user doesn't need to know where a product is filed.
  const searchAll = q.trim() !== "" && category == null && applyFilter(inRoom, { category: null, subcategory: null, retailer, query: q }).length === 0;
  const groups = useMemo(() => {
    const list = applyFilter(searchAll ? (all ?? []) : inRoom, { category, subcategory: sub, retailer, query: q })
      .sort((a, b) => Number(b.fit === "generated" || b.fit === "surface") - Number(a.fit === "generated" || a.fit === "surface") || a.name.localeCompare(b.name));
    return groupVersions(list);
  }, [all, room, category, sub, retailer, q, searchAll]); // eslint-disable-line react-hooks/exhaustive-deps
  const count = groups.reduce((n, g) => n + g.length, 0);
  const pick = (g: LibraryProduct[]) => g.find((p) => p.id === chosen[g[0].family]) ?? g[0];

  return (
    <div className="library">
      <div className="lib-filters">
        <div className="lib-row">
          <select className="input sm" value={room} aria-label="Room" onChange={(e) => { setRoom(e.target.value); setCategory(null); setSub(null); }}>
            {ROOMS.map(([id, label]) => <option key={id} value={id}>{label}</option>)}
          </select>
          <select className="input sm" value={retailer ?? ""} aria-label="Retailer" onChange={(e) => setRetailer(e.target.value || null)}>
            <option value="">All retailers</option>
            {retailers.map((r) => <option key={r} value={r}>{r}</option>)}
          </select>
        </div>
        <input className="input sm" placeholder="Search names, codes, colours" value={q} onChange={(e) => setQ(e.target.value)} aria-label="Search products" />
        <select className="input sm" value={category ?? ""} aria-label="Category" onChange={(e) => { setCategory(e.target.value || null); setSub(null); }}>
          <option value="">All categories ({inRoom.length})</option>
          {cats.map(([c, n]) => <option key={c} value={c}>{c} ({n})</option>)}
        </select>
        {subs.length > 0 && (
          <div className="chips lib-cats">
            <button className={`chip ${!sub ? "on" : ""}`} onClick={() => setSub(null)}>All</button>
            {subs.map(([c, n]) => <button key={c} className={`chip ${sub === c ? "on" : ""}`} onClick={() => setSub(c)}>{c} <span className="muted">{n}</span></button>)}
          </div>
        )}
        <span className="muted small">{count} product{count === 1 ? "" : "s"}{groups.length < count ? ` (${groups.length} with versions grouped)` : ""}{searchAll && count > 0 ? " found in other rooms" : ""}</span>
      </div>
      {error && <p className="problem small">{error}</p>}
      {all === null ? <p className="muted small">Loading products…</p> : groups.length === 0 ? <p className="muted small">No products match. Try another category or retailer, or clear the search.</p> : (
        <div className="lib-real">
          {groups.map((g) => {
            const p = pick(g);
            const k = kindInfo(p.kind);
            const price = p.pricePence ? `${money(p.pricePence)}${checkedText(p.checkedOn) ? ` · ${checkedText(p.checkedOn)}` : ""}` : "Price not shown";
            const versions = g.length > 1 && (
              <select className="input sm lib-version" value={p.id} aria-label={`Version of ${p.name}`} onChange={(e) => setChosen({ ...chosen, [p.family]: e.target.value })}>
                {g.map((v) => <option key={v.id} value={v.id}>{v.variantLabel || `${v.widthMm} × ${v.heightMm} × ${v.depthMm} mm`}{v.pricePence ? ` · ${money(v.pricePence)}` : ""}</option>)}
              </select>
            );
            if (p.fit === "surface") {
              const src = swatchImage(productFinishKey(p.shopKey));
              return (
                <div key={p.id} className="lib-item">
                  <button className="lib-real-card" onClick={() => onSurface(p)} title={`Use ${p.name} in the room`}>
                    <span className="lib-icon">{src && <img src={src} alt="" style={{ width: 44, height: 44, borderRadius: 8 }} />}</span>
                    <span className="lib-real-text">
                      <strong>{p.name}</strong>
                      <span className="muted small">{p.retailer} · {p.subcategory || p.category}</span>
                      <span className="small lib-price">{price}</span>
                      <span className="small ok-text">{(() => {
                        const u = p.spec?.uses ?? [];
                        const where = [u.includes("floor") && "the floor", u.includes("wall") && "walls", u.includes("ceiling") && "the ceiling"].filter(Boolean) as string[];
                        return `Click to put it on ${where.length ? where.join(where.length > 2 ? ", " : " or ").replace(/, ([^,]*)$/, " or $1") : "the floor or walls"}`;
                      })()}</span>
                    </span>
                  </button>
                  {versions}
                </div>
              );
            }
            const ok = p.fit === "generated" && p.config;
            return (
              <div key={p.id} className="lib-item">
                <button className={`lib-real-card ${ok ? "" : "disabled"}`} draggable={!!ok} disabled={!ok}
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
                    <span className="muted small">{p.retailer}{p.code ? ` ${p.code}` : ""} · {p.widthMm || "?"} × {p.heightMm || "?"} × {p.depthMm || "?"} mm</span>
                    <span className="small lib-price">{price}</span>
                    {!ok && <span className="small warn-text">{p.fitMessage}</span>}
                    {p.catalogueId && <span className="small ok-text">In My Catalogue</span>}
                  </span>
                </button>
                {versions}
              </div>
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
