import { useEffect, useMemo, useState } from "react";
import { api, errorText, Facet, money, Product, RETAILERS, RoomType, roomLabel, sizeText } from "../api";
import { Icon } from "./Icon";

export function CatalogueBrowser({ roomType, compact }: { roomType?: RoomType; compact?: boolean }) {
  const [facets, setFacets] = useState<Facet[]>([]);
  const [retailer, setRetailer] = useState<string>(RETAILERS[0]);
  const [category, setCategory] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [onlyRoom, setOnlyRoom] = useState(true);
  const [products, setProducts] = useState<Product[]>([]);
  const [selected, setSelected] = useState<Product | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => { api.catalogueFacets().then(setFacets).catch((e) => setError(errorText(e))); }, []);

  useEffect(() => {
    let alive = true;
    api.listProducts(retailer, category, query)
      .then((p) => alive && setProducts(p))
      .catch((e) => alive && setError(errorText(e)));
    return () => { alive = false; };
  }, [retailer, category, query]);

  const roomFilter = roomType && onlyRoom;
  const shown = useMemo(
    () => (roomFilter ? products.filter((p) => p.roomTypes.includes(roomType!)) : products),
    [products, roomFilter, roomType],
  );
  const categories = useMemo(() => {
    const fromFacets = facets.filter((f) => f.retailer === retailer).map((f) => f.category);
    if (!roomFilter) return fromFacets;
    return fromFacets.filter((c) => products.some((p) => p.category === c && p.roomTypes.includes(roomType!)) || c === category);
  }, [facets, retailer, roomFilter, products, roomType, category]);
  const retailerCount = (r: string) => facets.filter((f) => f.retailer === r).reduce((a, f) => a + f.count, 0);

  return (
    <div className={`catalogue ${compact ? "compact" : ""}`}>
      <div className="retailer-tabs" role="tablist">
        {RETAILERS.map((r) => (
          <button key={r} role="tab" aria-selected={retailer === r} className={retailer === r ? "on" : ""}
            onClick={() => { setRetailer(r); setCategory(null); setSelected(null); }}>
            {r}<span className="count">{retailerCount(r)}</span>
          </button>
        ))}
      </div>
      <div className="cat-tools">
        <label className="search">
          <Icon name="search" size={16} />
          <input placeholder={`Search ${retailer}`} value={query} onChange={(e) => setQuery(e.target.value)} />
        </label>
        {roomType && (
          <label className="check">
            <input type="checkbox" checked={onlyRoom} onChange={(e) => setOnlyRoom(e.target.checked)} />
            {roomLabel(roomType)} items only
          </label>
        )}
      </div>
      <div className="chips">
        <button className={category === null ? "chip on" : "chip"} onClick={() => setCategory(null)}>All</button>
        {categories.map((c) => (
          <button key={c} className={category === c ? "chip on" : "chip"} onClick={() => setCategory(c)}>{c}</button>
        ))}
      </div>
      {error && <p className="error">{error}</p>}
      <div className="product-list">
        {shown.length === 0 && <p className="muted pad">No products match.</p>}
        {shown.map((p) => (
          <button key={p.id} className={`product ${selected?.id === p.id ? "on" : ""}`} onClick={() => setSelected(p)}>
            <div className="product-thumb"><Icon name="box" size={26} /></div>
            <div className="product-body">
              <strong>{p.name}</strong>
              <span className="muted small">{p.category} · {sizeText(p)}</span>
            </div>
            <span className="price">{money(p.pricePence)}</span>
          </button>
        ))}
      </div>
      {selected && (
        <aside className="product-detail">
          <header>
            <h3>{selected.name}</h3>
            <button className="icon-btn" onClick={() => setSelected(null)} aria-label="Close"><Icon name="close" /></button>
          </header>
          <p className="big-price">{money(selected.pricePence)}</p>
          <dl>
            <dt>Retailer</dt><dd>{selected.retailer}</dd>
            <dt>Code</dt><dd>{selected.code}</dd>
            <dt>Category</dt><dd>{selected.category}</dd>
            <dt>Width</dt><dd>{selected.widthMm} mm</dd>
            <dt>Height</dt><dd>{selected.heightMm} mm</dd>
            <dt>Depth</dt><dd>{selected.depthMm} mm</dd>
            <dt>Suits</dt><dd>{selected.roomTypes.map(roomLabel).join(", ")}</dd>
            <dt>Price date</dt><dd>{selected.priceDate}</dd>
          </dl>
          <p className="muted small">{selected.description}</p>
          {selected.source === "sample" && (
            <p className="notice">Sample product for testing. The name, code, size and price are made up, not taken from {selected.retailer}.</p>
          )}
        </aside>
      )}
    </div>
  );
}
