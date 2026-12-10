import { useCallback, useEffect, useState } from "react";
import { api, errorText, Facet, money, Product, Project, RETAILERS, roomLabel, sizeText } from "../api";
import { AddToProjectDialog } from "./AddToProjectDialog";
import { ImportDialog } from "./ImportDialog";
import { Icon } from "./Icon";
import { ProductDetail } from "./ProductDetail";
import { ProductForm } from "./ProductForm";
import { ProductImage } from "./ProductImage";
import { useToast } from "./Toast";

const SORTS = [
  { id: "name", label: "Name A–Z" },
  { id: "price-asc", label: "Price: low to high" },
  { id: "price-desc", label: "Price: high to low" },
  { id: "newest", label: "Recently added" },
];

type Dialog =
  | { kind: "detail"; product: Product }
  | { kind: "form"; product?: Product }
  | { kind: "add"; product: Product }
  | { kind: "import" }
  | null;

/** Shop-style product browser. With `project`, "Add to Project" puts items straight into that project's basket. */
export function CatalogueBrowser({ project, compact, onBasketChanged }: {
  project?: Project; compact?: boolean; onBasketChanged?: () => void;
}) {
  const [facets, setFacets] = useState<Facet[] | null>(null);
  const [retailer, setRetailer] = useState<string | null>(null);
  const [category, setCategory] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState("name");
  const [onlyRoom, setOnlyRoom] = useState(true);
  const [products, setProducts] = useState<Product[]>([]);
  const [dialog, setDialog] = useState<Dialog>(null);
  const [error, setError] = useState<string | null>(null);
  const [version, setVersion] = useState(0);
  const toast = useToast();
  const reload = useCallback(() => setVersion((v) => v + 1), []);

  useEffect(() => { api.catalogueFacets().then(setFacets).catch((e) => setError(errorText(e))); }, [version]);

  const roomType = project && onlyRoom ? project.roomType : null;
  useEffect(() => {
    let alive = true;
    api.listProducts({ retailer, category, query, sort, roomType })
      .then((p) => { if (alive) { setProducts(p); setError(null); } })
      .catch((e) => alive && setError(errorText(e)));
    return () => { alive = false; };
  }, [retailer, category, query, sort, roomType, version]);

  const total = (facets ?? []).reduce((a, f) => a + f.count, 0);
  const retailerCount = (r: string) => (facets ?? []).filter((f) => f.retailer === r).reduce((a, f) => a + f.count, 0);
  const categories = Array.from(new Set((facets ?? []).filter((f) => !retailer || f.retailer === retailer).map((f) => f.category).filter(Boolean))).sort();

  async function add(p: Product) {
    if (!project) { setDialog({ kind: "add", product: p }); return; }
    try {
      await api.addToBasket(project.id, p.id, 1);
      toast(`Added ${p.name} to the basket`);
      onBasketChanged?.();
    } catch (e) { setError(errorText(e)); }
  }
  async function view(p: Product) {
    try { await api.openUrl(p.productUrl); } catch (e) { setError(errorText(e)); }
  }

  const tools = (
    <div className="cat-actions">
      <button className="btn sm primary" onClick={() => setDialog({ kind: "form" })}><Icon name="plus" size={15} /> Add product</button>
      <button className="btn sm" onClick={() => setDialog({ kind: "import" })}><Icon name="upload" size={15} /> Import spreadsheet</button>
    </div>
  );

  return (
    <div className={`catalogue ${compact ? "compact" : ""}`}>
      {facets && total === 0 ? (
        <div className="empty-state">
          <Icon name="box" size={compact ? 34 : 48} stroke={1.4} />
          <h2>Your catalogue is empty</h2>
          <p className="muted">Add the products you actually use, from B&amp;Q, Howdens, IKEA and Wickes, with their real prices, sizes, photos and links. Nothing is filled in for you.</p>
          <div className="empty-actions">
            <button className="btn primary" onClick={() => setDialog({ kind: "import" })}><Icon name="upload" size={16} /> Import a spreadsheet</button>
            <button className="btn" onClick={() => setDialog({ kind: "form" })}><Icon name="plus" size={16} /> Add one product</button>
          </div>
          <p className="muted small">New to importing? The import window has a blank spreadsheet template you can fill in.</p>
        </div>
      ) : (
        <>
          <div className="retailer-tabs" role="tablist">
            <button role="tab" aria-selected={retailer === null} className={retailer === null ? "on" : ""} onClick={() => { setRetailer(null); setCategory(null); }}>
              All<span className="count">{total}</span>
            </button>
            {RETAILERS.map((r) => (
              <button key={r} role="tab" aria-selected={retailer === r} className={retailer === r ? "on" : ""}
                onClick={() => { setRetailer(r); setCategory(null); }}>
                {r}<span className="count">{retailerCount(r)}</span>
              </button>
            ))}
          </div>
          <div className="cat-tools">
            <label className="search">
              <Icon name="search" size={16} />
              <input placeholder="Search name, code, colour…" value={query} onChange={(e) => setQuery(e.target.value)} />
            </label>
            <select className="input sm" value={sort} onChange={(e) => setSort(e.target.value)} aria-label="Sort products">
              {SORTS.map((s) => <option key={s.id} value={s.id}>{s.label}</option>)}
            </select>
            {!compact && tools}
          </div>
          {compact && tools}
          {project && (
            <label className="check">
              <input type="checkbox" checked={onlyRoom} onChange={(e) => setOnlyRoom(e.target.checked)} />
              Only items for a {roomLabel(project.roomType).toLowerCase()}
            </label>
          )}
          {categories.length > 0 && (
            <div className="chips">
              <button className={category === null ? "chip on" : "chip"} onClick={() => setCategory(null)}>All categories</button>
              {categories.map((c) => (
                <button key={c} className={category === c ? "chip on" : "chip"} onClick={() => setCategory(c)}>{c}</button>
              ))}
            </div>
          )}
          {error && <p className="error">{error}</p>}
          <div className="product-grid">
            {products.length === 0 && <p className="muted pad">No products match. Try clearing the search or filters.</p>}
            {products.map((p) => (
              <article key={p.id} className="pcard">
                <button className="pcard-main" onClick={() => setDialog({ kind: "detail", product: p })} aria-label={`Details for ${p.name}`}>
                  <ProductImage file={p.imageFile} size={40} />
                  <span className="pcard-retailer">{p.retailer}</span>
                  <strong className="pcard-name">{p.name}</strong>
                  <span className="pcard-size muted small">{sizeText(p)}</span>
                  <span className="pcard-code muted small">Code {p.code}</span>
                  <span className="price">{money(p.pricePence)}</span>
                </button>
                <div className="pcard-actions">
                  <button className="btn sm primary" onClick={() => add(p)}>Add to Project</button>
                  <button className="btn sm" onClick={() => view(p)} disabled={!p.productUrl}
                    title={p.productUrl ? "Opens the retailer's page in your web browser" : "No web link saved for this product"}>
                    <Icon name="link" size={14} /> View Product
                  </button>
                </div>
              </article>
            ))}
          </div>
        </>
      )}
      {dialog?.kind === "detail" && (
        <ProductDetail product={dialog.product} onClose={() => setDialog(null)}
          onAdd={() => { const p = dialog.product; setDialog(null); void add(p); }}
          onEdit={() => setDialog({ kind: "form", product: dialog.product })}
          onDeleted={() => { setDialog(null); reload(); }} />
      )}
      {dialog?.kind === "form" && (
        <ProductForm product={dialog.product} defaultRetailer={retailer ?? ""} onClose={() => setDialog(null)}
          onSaved={(p) => { toast(dialog.product ? `Saved ${p.name}` : `Added ${p.name}`); setDialog(null); reload(); }} />
      )}
      {dialog?.kind === "add" && <AddToProjectDialog product={dialog.product} onClose={() => setDialog(null)} />}
      {dialog?.kind === "import" && <ImportDialog onClose={() => setDialog(null)} onImported={reload} />}
    </div>
  );
}
