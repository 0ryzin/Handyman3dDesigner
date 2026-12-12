import { useCallback, useEffect, useState } from "react";
import { api, errorText, Facet, money, Product, ProductConfig, Project, sizeText } from "../api";
import { AddProductsDialog } from "./AddProductsDialog";
import { AddToProjectDialog } from "./AddToProjectDialog";
import { useSuppliers, useTaxonomy } from "./hooks";
import { Icon } from "./Icon";
import { DuplicatesView, RecheckList, SuppliersView } from "./ManageViews";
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

/**
 * Shop-style product browser. Inside a project there are two separate actions: "Add to Room" puts
 * the product in the room design (to position it), "Add to Basket" puts it in the project's basket
 * (its quantity and price). Outside a project, "Add to a Project's Basket…" asks which project.
 */
export function CatalogueBrowser({ project, compact, onBasketChanged, onAddToRoom }: {
  project?: Project; compact?: boolean; onBasketChanged?: () => void;
  onAddToRoom?: (config: ProductConfig) => void;
}) {
  const [facets, setFacets] = useState<Facet[] | null>(null);
  const [tab, setTab] = useState<"browse" | "recheck" | "dups" | "suppliers">("browse");
  const [room, setRoom] = useState<string | null>(project && project.roomType !== "other" ? project.roomType : null);
  const [verification, setVerification] = useState<string | null>(null);
  const { suppliers } = useSuppliers();
  const rooms = useTaxonomy();
  const [retailer, setRetailer] = useState<string | null>(null);
  const [category, setCategory] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState("name");
  const [recheckCount, setRecheckCount] = useState(0);
  const [products, setProducts] = useState<Product[]>([]);
  const [dialog, setDialog] = useState<Dialog>(null);
  const [error, setError] = useState<string | null>(null);
  const [version, setVersion] = useState(0);
  const toast = useToast();
  const reload = useCallback(() => setVersion((v) => v + 1), []);
  const [compat, setCompat] = useState<Map<number, [string, string]>>(new Map());
  useEffect(() => {
    api.catalogueCompatAll().then((l) => setCompat(new Map(l.map(([id, st, msg]) => [id, [st, msg]])))).catch(() => undefined);
  }, [version]);
  const pictures = (r: string) => suppliers.find((s) => s.name === r)?.showPictures ?? true;

  useEffect(() => {
    api.catalogueFacets().then(setFacets).catch((e) => setError(errorText(e)));
    api.recheckList().then((l) => setRecheckCount(l.length)).catch(() => undefined);
  }, [version]);

  useEffect(() => {
    let alive = true;
    api.listProducts({ retailer, category, query, sort, roomType: room, includeShared: true, verification })
      .then((p) => { if (alive) { setProducts(p); setError(null); } })
      .catch((e) => alive && setError(errorText(e)));
    return () => { alive = false; };
  }, [retailer, category, query, sort, room, verification, version]);

  const inRoom = (f: Facet) => room === null || f.room === room || f.room === "";
  const total = (facets ?? []).reduce((a, f) => a + f.count, 0);
  const roomCount = (id: string) => (facets ?? []).filter((f) => f.room === id).reduce((a, f) => a + f.count, 0);
  const retailerCount = (r: string) => (facets ?? []).filter((f) => f.retailer === r && inRoom(f)).reduce((a, f) => a + f.count, 0);
  const roomCats = rooms.find((r) => r.id === room)?.categories ?? [];
  const seenCats = (facets ?? []).filter((f) => inRoom(f) && (!retailer || f.retailer === retailer)).map((f) => f.category).filter(Boolean);
  const categories = Array.from(new Set([...(room ? roomCats : []), ...seenCats])).sort((a, b) => a.localeCompare(b));
  const hasCat = (c: string) => (facets ?? []).some((f) => f.category === c && inRoom(f) && (!retailer || f.retailer === retailer));

  async function add(p: Product) {
    if (!project) { setDialog({ kind: "add", product: p }); return; }
    try {
      await api.addToBasket(project.id, p.id, 1);
      toast(`Added ${p.name} to the basket`);
      onBasketChanged?.();
    } catch (e) { setError(errorText(e)); }
  }
  async function addToRoom(p: Product) {
    try {
      const fit = await api.catalogueCompat(p.id);
      if (!fit.config) { setError(`${p.name}: ${fit.message}`); return; }
      onAddToRoom?.(fit.config);
    } catch (e) { setError(errorText(e)); }
  }
  async function view(p: Product) {
    try { await api.openUrl(p.productUrl); } catch (e) { setError(errorText(e)); }
  }

  const tools = (
    <div className="cat-actions">
      <button className="btn sm primary" onClick={() => setDialog({ kind: "import" })}><Icon name="upload" size={15} /> Add products…</button>
      <button className="btn sm" onClick={() => setDialog({ kind: "form" })}><Icon name="plus" size={15} /> Add one by hand</button>
    </div>
  );

  return (
    <div className={`catalogue ${compact ? "compact" : ""}`}>
      {facets && total === 0 ? (
        <div className="empty-state">
          <Icon name="box" size={compact ? 34 : 48} stroke={1.4} />
          <h2>Your catalogue is empty</h2>
          <p className="muted">Add the products you actually use. Browse a retailer under <strong>Shop</strong> and add products from their pages, paste product links or the text of product pages, or load a spreadsheet, and check each product before it is added. Nothing is filled in for you.</p>
          <div className="empty-actions">
            <button className="btn primary" onClick={() => setDialog({ kind: "import" })}><Icon name="upload" size={16} /> Add products…</button>
            <button className="btn" onClick={() => setDialog({ kind: "form" })}><Icon name="plus" size={16} /> Add one product</button>
          </div>
          <p className="muted small">New to bulk entry? The Add products window has a blank spreadsheet template with instructions.</p>
        </div>
      ) : (
        <>
          {!compact && (
            <div className="view-tabs">
              <button className={tab === "browse" ? "on" : ""} onClick={() => setTab("browse")}>Browse</button>
              <button className={tab === "recheck" ? "on" : ""} onClick={() => setTab("recheck")}>Re-check list{recheckCount > 0 && <span className="count">{recheckCount}</span>}</button>
              <button className={tab === "dups" ? "on" : ""} onClick={() => setTab("dups")}>Possible duplicates</button>
              <button className={tab === "suppliers" ? "on" : ""} onClick={() => setTab("suppliers")}>Suppliers</button>
            </div>
          )}
          {tab === "recheck" && <RecheckList onChanged={reload} onOpen={(p) => setDialog({ kind: "detail", product: p })} />}
          {tab === "dups" && <DuplicatesView onOpen={(p) => setDialog({ kind: "detail", product: p })} />}
          {tab === "suppliers" && <SuppliersView />}
          {tab === "browse" && (<>
          <div className="retailer-tabs" role="tablist" aria-label="Room">
            <button role="tab" aria-selected={room === null} className={room === null ? "on" : ""} onClick={() => { setRoom(null); setCategory(null); }}>All rooms</button>
            {rooms.map((r) => (
              <button key={r.id} role="tab" aria-selected={room === r.id} className={room === r.id ? "on" : ""} onClick={() => { setRoom(r.id); setCategory(null); }}>
                {r.label}<span className="count">{roomCount(r.id)}</span>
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
          <div className="chips" aria-label="Supplier">
            <button className={retailer === null ? "chip on" : "chip"} onClick={() => { setRetailer(null); setCategory(null); }}>All suppliers</button>
            {suppliers.map((s) => (
              <button key={s.name} className={retailer === s.name ? "chip on" : "chip"} onClick={() => { setRetailer(s.name); setCategory(null); }}>
                {s.name}<span className="count">{retailerCount(s.name)}</span>
              </button>
            ))}
            <select className="input sm" value={verification ?? ""} onChange={(e) => setVerification(e.target.value || null)} aria-label="Checked status">
              <option value="">Verified and unchecked</option>
              <option value="verified">Verified only</option>
              <option value="needs_checking">Needs checking only</option>
            </select>
          </div>
          {categories.length > 0 && (
            <div className="chips">
              <button className={category === null ? "chip on" : "chip"} onClick={() => setCategory(null)}>All categories</button>
              {categories.map((c) => (
                <button key={c} className={category === c ? "chip on" : "chip"} disabled={!hasCat(c) && category !== c} onClick={() => setCategory(c)}>{c}</button>
              ))}
            </div>
          )}
          {error && <p className="error">{error}</p>}
          <div className="product-grid">
            {products.length === 0 && <p className="muted pad">No products match. Try clearing the search or filters.</p>}
            {products.map((p) => (
              <article key={p.id} className="pcard">
                <button className="pcard-main" onClick={() => setDialog({ kind: "detail", product: p })} aria-label={`Details for ${p.name}`}>
                  <ProductImage file={p.imageFile} url={p.imageUrl} allowUrl={pictures(p.retailer)} size={40} />
                  <span className="pcard-retailer">{p.retailer}</span>
                  <strong className="pcard-name">{p.name}</strong>
                  <span className="pcard-size muted small">{sizeText(p)}</span>
                  <span className="pcard-code muted small">Code {p.code}</span>
                  <span className="price">{p.pricePence ? money(p.pricePence) : <span className="muted small">No price</span>}</span>
                  {compat.get(p.id)?.[0] === "generated" && <span className="badge room-ok" title={compat.get(p.id)?.[1]}>Can go in a room</span>}
                  {compat.get(p.id)?.[0] === "needs-sizes" && <span className="badge muted-badge" title={compat.get(p.id)?.[1]}>Needs sizes for the room</span>}
                  <span className={`badge ${p.verification === "verified" ? "ok" : "warn"}`}>{p.verification === "verified" ? "Verified" : "Needs checking"}{p.recheckDue && p.verification === "verified" ? " · re-check price" : ""}</span>
                </button>
                <div className="pcard-actions">
                  {project && onAddToRoom && (
                    <button className="btn sm primary" onClick={() => addToRoom(p)} disabled={compat.get(p.id)?.[0] !== "generated"}
                      title={compat.get(p.id)?.[0] === "generated" ? "Puts it in the room design so you can position it. It isn't added to the basket." : compat.get(p.id)?.[1]}>Add to Room</button>
                  )}
                  <button className={`btn sm ${project && onAddToRoom ? "" : "primary"}`} onClick={() => add(p)}
                    title={project ? "Adds it to this project's basket and total. It isn't placed in the room." : "Choose a project and add it to that project's basket"}>
                    <Icon name="cart" size={14} /> {project ? "Add to Basket" : "Add to a Project's Basket…"}
                  </button>
                  <button className="btn sm" onClick={() => view(p)} disabled={!p.productUrl}
                    title={p.productUrl ? "Opens the retailer's page in your web browser" : "No web link saved for this product"}>
                    <Icon name="link" size={14} /> View Product
                  </button>
                </div>
              </article>
            ))}
          </div>
          </>)}
        </>
      )}
      {dialog?.kind === "detail" && (
        <ProductDetail product={dialog.product} onClose={() => { setDialog(null); reload(); }}
          onAdd={() => { const p = dialog.product; setDialog(null); void add(p); }}
          addLabel={project ? "Add to Basket" : "Add to a Project's Basket…"}
          onAddToRoom={project && onAddToRoom && compat.get(dialog.product.id)?.[0] === "generated" ? () => { const p = dialog.product; setDialog(null); void addToRoom(p); } : undefined}
          onEdit={() => setDialog({ kind: "form", product: dialog.product })}
          onDeleted={() => { setDialog(null); reload(); }} />
      )}
      {dialog?.kind === "form" && (
        <ProductForm product={dialog.product} defaultRetailer={retailer ?? ""} onClose={() => setDialog(null)}
          onSaved={(p) => { toast(dialog.product ? `Saved ${p.name}` : `Added ${p.name}`); setDialog(null); reload(); }} />
      )}
      {dialog?.kind === "add" && <AddToProjectDialog product={dialog.product} onClose={() => setDialog(null)} />}
      {dialog?.kind === "import" && <AddProductsDialog defaultSupplier={retailer ?? ""} onClose={() => setDialog(null)} onImported={reload} />}
    </div>
  );
}
