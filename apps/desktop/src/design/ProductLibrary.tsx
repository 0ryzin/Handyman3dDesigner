import { useEffect, useState } from "react";
import { api, money, Product, ProductConfig } from "../api";
import { ProductImage } from "../components/ProductImage";
import { Icon } from "../components/Icon";
import { KINDS } from "./products";

type Real = { product: Product; config: ProductConfig; pictures: boolean };

/** Products from My Catalogue that the room can show at their real size. */
function useRealProducts() {
  const [list, setList] = useState<Real[] | null>(null);
  const [notYet, setNotYet] = useState(0);
  useEffect(() => {
    let alive = true;
    (async () => {
      try {
        const [compat, products, suppliers] = await Promise.all([
          api.catalogueCompatAll(),
          api.listProducts({ retailer: null, category: null, query: "", sort: "name", roomType: null, includeShared: true, verification: null }),
          api.listRetailers(),
        ]);
        const ok = new Set(compat.filter(([, st]) => st === "generated").map(([id]) => id));
        const ids = products.filter((p) => ok.has(p.id)).slice(0, 80);
        const configs = await Promise.all(ids.map((p) => api.catalogueCompat(p.id).then((k) => k.config).catch(() => null)));
        const out: Real[] = [];
        ids.forEach((p, i) => {
          const config = configs[i];
          if (config) out.push({ product: p, config, pictures: suppliers.find((s) => s.name === p.retailer)?.showPictures ?? true });
        });
        if (alive) { setList(out); setNotYet(compat.filter(([, st]) => st === "needs-sizes").length); }
      } catch { if (alive) setList([]); }
    })();
    return () => { alive = false; };
  }, []);
  return { list, notYet };
}

/**
 * The product library. Clicking a product opens its options (it is never placed by the click);
 * dragging it into the room places it there.
 */
export function ProductLibrary({ defaults, onOpen, onDragStart, onDragEnd, onShop }: {
  defaults: ProductConfig[];
  onShop: () => void;
  onOpen: (c: ProductConfig) => void;
  onDragStart: (c: ProductConfig) => void;
  onDragEnd: () => void;
}) {
  const { list: real, notYet } = useRealProducts();
  const [q, setQ] = useState("");
  const shown = (real ?? []).filter((r) => !q.trim() || `${r.product.name} ${r.product.retailer} ${r.product.code}`.toLowerCase().includes(q.trim().toLowerCase()));
  return (
    <div className="library">
      <p className="muted small">Click a product to choose its size and colour, or drag it straight into the room.</p>
      <h4 className="lib-group">From My Catalogue</h4>
      {real === null ? <p className="muted small">Loading…</p> : real.length === 0 ? (
        <p className="muted small">Real products you add to My Catalogue (for example from Shop) appear here when they can be shown in the room.{notYet > 0 && ` ${notYet} need their sizes first.`}</p>
      ) : (
        <>
          {real.length > 6 && <input className="input sm" placeholder="Search your products" value={q} onChange={(e) => setQ(e.target.value)} aria-label="Search your products" />}
          <div className="lib-real">
            {shown.map((r) => (
              <button key={r.product.id} className="lib-real-card" draggable title={`${r.product.name} (${r.product.retailer} ${r.product.code})`}
                onClick={() => onOpen(r.config)}
                onDragStart={(e) => {
                  e.dataTransfer.setData("application/x-h3d-product", r.config.kind);
                  e.dataTransfer.effectAllowed = "copy";
                  onDragStart(r.config);
                }}
                onDragEnd={onDragEnd}>
                <ProductImage file={r.product.imageFile} url={r.product.imageUrl} allowUrl={r.pictures} size={22} className="thumb" />
                <span className="lib-real-text">
                  <strong>{r.product.name}</strong>
                  <span className="muted small">{r.product.retailer} · {r.product.widthMm}×{r.product.heightMm}×{r.product.depthMm} mm{r.product.pricePence ? ` · ${money(r.product.pricePence)}` : ""}</span>
                </span>
              </button>
            ))}
          </div>
          {notYet > 0 && <p className="muted small">{notYet} more in My Catalogue need their sizes before they can go in the room.</p>}
        </>
      )}
      <div className="lib-shop-row">
        <button className="btn primary" onClick={onShop}><Icon name="shop" size={16} /> Browse real products</button>
        <span className="muted small">B&Q, IKEA and Wickes products at their real sizes.</span>
      </div>
      {(["kitchen", "bathroom", "bedroom"] as const).map((room) => (
        <div key={room}>
          <h4 className="lib-group">{room === "kitchen" ? "Make your own: kitchen" : room === "bathroom" ? "Make your own: bathroom" : "Make your own: bedroom"}</h4>
          <div className="lib-grid">
            {KINDS.filter((k) => k.room === room).map((k) => {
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
