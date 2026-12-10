import { useCallback, useEffect, useState } from "react";
import { api, CategoryLink, errorText, money, Product, RoomInfo, Supplier } from "../api";
import { Icon } from "../components/Icon";
import { ProductImage } from "../components/ProductImage";
import { useToast } from "../components/Toast";

/**
 * Shop Products: choose a retailer and a category, and the retailer's own website opens in the
 * Shop window. On any product page, "Add this product to My Catalogue" brings it into the app
 * (you check the details first). Nothing is copied from the retailer unless you press that button.
 */
export function ShopScreen({ onOpenCatalogue }: { onOpenCatalogue: () => void }) {
  const [suppliers, setSuppliers] = useState<Supplier[]>([]);
  const [rooms, setRooms] = useState<RoomInfo[]>([]);
  const [links, setLinks] = useState<CategoryLink[]>([]);
  const [retailer, setRetailer] = useState<string | null>(null);
  const [room, setRoom] = useState<string>("kitchen");
  const [recent, setRecent] = useState<Product[]>([]);
  const [error, setError] = useState<string | null>(null);
  const toast = useToast();

  const load = useCallback(() => {
    Promise.all([api.listRetailers(), api.taxonomy(), api.retailerLinks()])
      .then(([s, t, l]) => {
        const shops = s.filter((x) => x.website);
        setSuppliers(shops);
        setRooms(t);
        setLinks(l);
        setRetailer((r) => r ?? shops[0]?.name ?? null);
      })
      .catch((e) => setError(errorText(e)));
  }, []);
  useEffect(load, [load]);
  // Reload links when the Shop window saves one.
  useEffect(() => {
    const h = () => load();
    window.addEventListener("h3d-links-changed", h);
    return () => window.removeEventListener("h3d-links-changed", h);
  }, [load]);
  useEffect(() => {
    if (!retailer) return;
    api.listProducts({ retailer, category: null, query: "", sort: "newest", roomType: null, includeShared: false, verification: null })
      .then((p) => setRecent(p.slice(0, 8)))
      .catch(() => undefined);
  }, [retailer]);

  const shop = suppliers.find((s) => s.name === retailer) ?? null;
  const roomInfo = rooms.find((r) => r.id === room);

  async function open(url: string, hint?: string) {
    try {
      await api.shopOpen(url);
      if (hint) toast(hint);
    } catch (e) { setError(errorText(e)); }
  }
  async function togglePictures(on: boolean) {
    if (!shop) return;
    try { await api.setRetailerPictures(shop.name, on); load(); } catch (e) { setError(errorText(e)); }
  }

  return (
    <div className="page shop">
      <header className="page-head">
        <div>
          <h1>Shop Products</h1>
          <p className="muted">Browse a retailer's own website here. On any product page, press <strong>Add this product to My Catalogue</strong>. You'll check the details before anything is saved.</p>
        </div>
        <button className="btn" onClick={onOpenCatalogue}><Icon name="catalogue" size={16} /> My Catalogue</button>
      </header>
      {error && <p className="problem">{error}</p>}

      <div className="shop-retailers" role="tablist" aria-label="Retailer">
        {suppliers.map((s) => (
          <button key={s.name} role="tab" aria-selected={retailer === s.name} className={`shop-retailer ${retailer === s.name ? "on" : ""}`} onClick={() => setRetailer(s.name)}>
            <strong>{s.name}</strong>
            <span className="muted small">{s.hosts[0] ?? ""}</span>
          </button>
        ))}
      </div>

      {shop && (
        <div className="shop-body">
          <section className="shop-cats">
            <div className="shop-cats-head">
              <h2>{shop.name}</h2>
              <button className="btn primary" onClick={() => open(shop.website)}><Icon name="link" size={15} /> Open {shop.name}'s website</button>
            </div>
            <div className="chips" role="tablist" aria-label="Room">
              {rooms.map((r) => (
                <button key={r.id} role="tab" aria-selected={room === r.id} className={`chip ${room === r.id ? "on" : ""}`} onClick={() => setRoom(r.id)}>{r.label}</button>
              ))}
            </div>
            <div className="shop-cat-grid">
              {roomInfo?.categories.map((cat) => {
                const link = links.find((l) => l.retailer === shop.name && l.room === room && l.category === cat);
                return (
                  <button key={cat} className="shop-cat" onClick={() => link
                    ? open(link.url)
                    : open(shop.website, `Opened ${shop.name}'s home page. Use their menu or search to find "${cat}". When you're on the right page, press "Use this page for a category" to remember it.`)}>
                    <strong>{cat}</strong>
                    <span className={`small ${link ? "ok-text" : "muted"}`}>{link ? (link.addedBy === "user" ? "Your saved page" : "Goes straight there") : "Opens the home page"}</span>
                  </button>
                );
              })}
            </div>
            <label className="check pictures">
              <input type="checkbox" checked={shop.showPictures} onChange={(e) => togglePictures(e.target.checked)} />
              Show {shop.name}'s product pictures in the app
            </label>
            <p className="muted small">Pictures are shown live from {shop.name}'s website on this computer. They're never downloaded, saved or shared. Untick this if you'd rather not show them; you can always add your own photo to a product.</p>
          </section>

          <aside className="shop-side">
            <section className="d-card">
              <h3>How it works</h3>
              <ol className="steps-list">
                <li>Pick a category, or open the website and browse as normal.</li>
                <li>Open a product's page.</li>
                <li>Press <strong>Add this product to My Catalogue</strong> at the bottom right of the page.</li>
                <li>Check the details here, then save. Products that fit in a room can be placed from the room designer's <em>Add products</em> tab.</li>
              </ol>
              <p className="muted small">The app only reads a page when you press the button. It never visits or copies pages by itself.</p>
            </section>
            <section className="d-card">
              <h3>Recently added from {shop.name}</h3>
              {recent.length === 0 ? <p className="muted small">Nothing yet.</p> : (
                <ul className="recent-list">
                  {recent.map((p) => (
                    <li key={p.id}>
                      <ProductImage file={p.imageFile} url={p.imageUrl} allowUrl={shop.showPictures} size={20} className="thumb" />
                      <span className="recent-name">{p.name}<span className="muted small"> · {p.pricePence ? money(p.pricePence) : "no price"}</span></span>
                    </li>
                  ))}
                </ul>
              )}
            </section>
          </aside>
        </div>
      )}
    </div>
  );
}
