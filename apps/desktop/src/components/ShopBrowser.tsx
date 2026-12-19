import { CheckHistory, ManualCheck, PriceBadge, priceLine } from "./PriceCheck";
import { subcategoriesOf } from "./productFilters";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api, designApi, errorText, money, ProductConfig, RoomInfo, SceneView, ShopEntry, Supplier } from "../api";
import { Icon } from "./Icon";
import { Modal } from "./Modal";
import { ProductImage } from "./ProductImage";
import { useToast } from "./Toast";
import { ProductPreview3D } from "../design/ProductPreview3D";
import { kindInfo } from "../design/products";
import { ModelThumb } from "./ModelThumb";
import { clearUserTexture, productFinishKey, productFinishKeys, registerProductFinishes, setUserTexture, swatchImage } from "../design/finishes";

const ROOMS: [string, string][] = [["kitchen", "Kitchen"], ["bathroom", "Bathroom"], ["bedroom", "Bedroom"], ["flooring", "Floors and paint"], ["general", "Lighting"]];
const STATUS: Record<string, [string, string]> = {
  verified: ["Checked", "st-found"],
  uncertain: ["Please check", "st-guessed"],
  missing: ["Not given", "st-missing"],
};

function sizeOf(e: ShopEntry) {
  const v = (n: number) => (n ? String(n) : "?");
  return `${v(e.widthMm)} × ${v(e.heightMm)} × ${v(e.depthMm)} mm`;
}
function priceOf(e: ShopEntry) {
  return e.livePricePence || e.pricePence;
}
function dateText(iso: string) {
  const d = new Date(iso + "T12:00:00");
  return isNaN(d.getTime()) ? iso : d.toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" });
}

/** Retailer photo; otherwise a picture of the product's own model (labelled), never a blank. */
function Thumb({ e, pictures, big }: { e: ShopEntry; pictures: boolean; big?: boolean }) {
  if (e.imageUrl && pictures) return <ProductImage file="" url={e.imageUrl} size={big ? 64 : 36} className={big ? "shop-photo-big" : "shop-photo"} />;
  if (e.fit === "surface") return <SurfaceSwatch e={e} />;
  if (e.config) return <ModelThumb config={e.config} className={big ? "big" : ""} label={big ? "No photo: this is the model" : "Model"} />;
  const k = kindInfo(e.spec.kind);
  return (
    <div className={`shop-noimg ${big ? "big" : ""}`}>
      {k && <svg viewBox="0 0 100 100" aria-hidden="true"><path d={k.icon} /></svg>}
      <span className="small muted">No photo</span>
    </div>
  );
}

/**
 * The built-in catalogue of real products: choose a room and a category, filter and sort, open a
 * product to compare the retailer's photo with how it will look in the room, then add it to My
 * Catalogue or straight to a room.
 */
export function ShopBrowser({ inRoom, startRoom, onAddToRoom, basketProjectId }: {
  /** True inside the room designer ("Add to Room" places it straight in this room). */
  inRoom?: boolean;
  /** The open project: shows "Add to Basket" (adds to its basket without placing it). */
  basketProjectId?: number;
  startRoom?: string;
  /** Called with the product's catalogue entry made ready for the room. */
  onAddToRoom: (config: ProductConfig, entry: ShopEntry) => void;
}) {
  const [entries, setEntries] = useState<ShopEntry[] | null>(null);
  const [suppliers, setSuppliers] = useState<Supplier[]>([]);
  const [taxonomy, setTaxonomy] = useState<RoomInfo[]>([]);
  const [room, setRoom] = useState(startRoom && ROOMS.some(([r]) => r === startRoom) ? startRoom : "bathroom");
  const [category, setCategory] = useState<string | null>(null);
  const [sub, setSub] = useState<string | null>(null);
  const [retailer, setRetailer] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState("name");
  const [onlyFits, setOnlyFits] = useState(false);
  const [detail, setDetail] = useState<string | null>(null);
  const [reading, setReading] = useState<{ done: number; total: number } | null>(null);
  const stop = useRef(false);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(() => {
    api.shopList().then(setEntries).catch((e) => setError(errorText(e)));
  }, []);
  useEffect(() => {
    load();
    api.listRetailers().then(setSuppliers).catch(() => undefined);
    api.taxonomy().then(setTaxonomy).catch(() => undefined);
    return () => { stop.current = true; };
  }, [load]);
  const replace = (e: ShopEntry) => setEntries((l) => (l ? l.map((x) => (x.key === e.key ? e : x)) : l));
  const pictures = (r: string) => suppliers.find((s) => s.name === r)?.showPictures ?? true;

  const inRoomList = (entries ?? []).filter((e) => e.room === room);
  const cats = (taxonomy.find((t) => t.id === room)?.categories ?? []).filter((c) => inRoomList.some((e) => e.category === c));
  useEffect(() => { if (category && !cats.includes(category)) setCategory(null); }, [room]); // eslint-disable-line react-hooks/exhaustive-deps
  const retailers = Array.from(new Set(inRoomList.map((e) => e.retailer))).sort();
  const subs = subcategoriesOf(inRoomList, category);
  // Long lists show 120 products at a time (with "Show more"), so opening a big category stays quick.
  const [limit, setLimit] = useState(120);
  const shown = useMemo(() => {
    const q = query.trim().toLowerCase();
    const l = inRoomList.filter((e) =>
      (!category || e.category === category) && (!sub || e.subcategory === sub) && (!retailer || e.retailer === retailer) && (!onlyFits || e.fit === "generated")
      && (!q || `${e.name} ${e.code} ${e.colour} ${e.retailer}`.toLowerCase().includes(q)));
    const by: Record<string, (a: ShopEntry, b: ShopEntry) => number> = {
      name: (a, b) => a.name.localeCompare(b.name),
      priceLow: (a, b) => (priceOf(a) || 1e9) - (priceOf(b) || 1e9),
      priceHigh: (a, b) => priceOf(b) - priceOf(a),
      width: (a, b) => a.widthMm - b.widthMm,
    };
    const sorted = [...l].sort(by[sort]);
    // Versions of one product show as one card (the first in the sort order).
    const seen = new Set<string>();
    return sorted.filter((e) => !e.family || (seen.has(e.family) ? false : (seen.add(e.family), true)));
  }, [entries, room, category, sub, retailer, query, sort, onlyFits]);
  useEffect(() => setLimit(120), [room, category, sub, retailer, query, sort, onlyFits]);
  const families = useMemo(() => {
    const m = new Map<string, ShopEntry[]>();
    for (const x of entries ?? []) if (x.family) m.set(x.family, [...(m.get(x.family) ?? []), x]);
    return m;
  }, [entries]);
  const versions = (e: ShopEntry) => (e.family ? families.get(e.family) ?? [e] : [e]);

  // Photos load by themselves for the products on screen: each product's own page is read once,
  // one at a time and unhurried. Products whose page couldn't be read can be tried again.
  const runId = useRef(0);
  async function readList(list: ShopEntry[]) {
    const id = ++runId.current;
    if (!list.length) return;
    setReading({ done: 0, total: list.length });
    for (let i = 0; i < list.length; i++) {
      if (runId.current !== id || stop.current) return;
      try { replace(await api.shopRead(list[i].key)); } catch { /* shown on the card */ }
      if (runId.current !== id) return;
      setReading({ done: i + 1, total: list.length });
      if (i + 1 < list.length) await new Promise((r) => setTimeout(r, 1200));
    }
    if (runId.current === id) setReading(null);
  }
  // Only retailers whose pages can be read by the app are tried automatically (B&Q and Wickes
  // refuse programs; see the build report). Others can still be tried with the button.
  const auto = (e: ShopEntry) => !e.readAt && !e.imageUrl && pictures(e.retailer) && e.retailer === "IKEA" && e.fit !== "surface";
  const unread = shown.filter(auto).map((e) => e.key).join(",");
  useEffect(() => {
    if (!entries || !unread) return;
    const t = setTimeout(() => void readList(shown.filter(auto).slice(0, 24)), 300);
    return () => { clearTimeout(t); runId.current++; setReading(null); };
  }, [unread, suppliers.length]); // eslint-disable-line react-hooks/exhaustive-deps
  // Howdens pages are never read (its terms), so its products aren't offered for picture loading.
  const failed = shown.filter((e) => !e.imageUrl && pictures(e.retailer) && e.fit !== "surface" && e.retailer !== "Howdens" && (e.readAt || e.retailer !== "IKEA"));

  const open = entries?.find((e) => e.key === detail) ?? null;
  return (
    <div className="shopb">
      <div className="shopb-top">
        <div className="seg" role="tablist" aria-label="Room">
          {ROOMS.map(([id, label]) => (
            <button key={id} role="tab" aria-selected={room === id} className={room === id ? "on" : ""} onClick={() => { setRoom(id); setCategory(null); setSub(null); }}>{label}</button>
          ))}
        </div>
        <input className="input" placeholder="Search names, codes and colours" value={query} onChange={(e) => setQuery(e.target.value)} aria-label="Search products" />
        <select className="input" value={sort} onChange={(e) => setSort(e.target.value)} aria-label="Sort">
          <option value="name">Name</option>
          <option value="priceLow">Price: low to high</option>
          <option value="priceHigh">Price: high to low</option>
          <option value="width">Width</option>
        </select>
      </div>
      <div className="shopb-body">
        <nav className="shopb-cats" aria-label="Categories">
          <button className={!category ? "on" : ""} onClick={() => { setCategory(null); setSub(null); }}>All {ROOMS.find(([r]) => r === room)?.[1].toLowerCase()} products <span>{inRoomList.length}</span></button>
          {cats.map((c) => (
            <div key={c} className="shopb-cat">
              <button className={category === c && !sub ? "on" : ""} onClick={() => { setCategory(c); setSub(null); }}>{c} <span>{inRoomList.filter((e) => e.category === c).length}</span></button>
              {category === c && subs.map(([sc, n]) => (
                <button key={sc} className={`shopb-sub ${sub === sc ? "on" : ""}`} onClick={() => setSub(sc)}>{sc} <span>{n}</span></button>
              ))}
            </div>
          ))}
          <div className="shopb-filters">
            <h4>Retailer</h4>
            <label className="check"><input type="radio" checked={!retailer} onChange={() => setRetailer(null)} /> All</label>
            {retailers.map((r) => (
              <label key={r} className="check"><input type="radio" checked={retailer === r} onChange={() => setRetailer(r)} /> {r}</label>
            ))}
            <label className="check"><input type="checkbox" checked={onlyFits} onChange={(e) => setOnlyFits(e.target.checked)} /> Only ones that can go in a room</label>
          </div>
        </nav>
        <section className="shopb-main">
          <div className="shopb-bar">
            <span className="muted small">{shown.length} product{shown.length === 1 ? "" : "s"}</span>
            <span className="spacer" />
            {reading
              ? <span className="small muted">Loading photos from the retailers' pages… {reading.done} of {reading.total}</span>
              : failed.length > 0 && <button className="btn sm" onClick={() => void readList(failed)} title={failed[0].readProblem}>Try to load {failed.length} missing photo{failed.length === 1 ? "" : "s"}</button>}
          </div>
          {error && <p className="problem">{error}</p>}
          {entries === null ? <p className="muted pad">Loading…</p> : shown.length === 0 ? <p className="muted pad">No products match. Try another category or clear the search.</p> : (
            <div className="shopb-grid">
              {shown.slice(0, limit).map((e) => (
                <button key={e.key} className="shopb-card" onClick={() => setDetail(e.key)}>
                  <Thumb e={e} pictures={pictures(e.retailer)} />
                  <span className="shopb-retailer">{e.retailer}</span>
                  <strong className="shopb-name">{e.name}</strong>
                  <span className="muted small">{sizeOf(e)}</span>
                  <span className="shopb-price">{priceOf(e) ? money(priceOf(e)) : <span className="muted small">Price not shown</span>}</span>
                  <span className="shopb-badges">
                    {e.fit === "surface" ? <span className="badge room-ok">For floors or walls</span> : e.fit === "generated" ? <span className="badge room-ok">Can go in a room</span> : e.fit === "needs-sizes" ? <span className="badge muted-badge">Needs a size</span> : <span className="badge muted-badge">Catalogue only</span>}
                    {e.catalogueId && <span className="badge ok"><Icon name="check" size={12} /> In My Catalogue</span>}
                    {versions(e).length > 1 && <span className="badge">{versions(e).length} versions</span>}
                  </span>
                </button>
              ))}
              {shown.length > limit && (
                <button className="btn shopb-more" onClick={() => setLimit((n) => n + 120)}>Show {Math.min(120, shown.length - limit)} more of {shown.length - limit}</button>
              )}
            </div>
          )}
        </section>
      </div>
      {open && (
        <ShopDetail entry={open} versions={versions(open)} onVersion={setDetail} pictures={pictures(open.retailer)} inRoom={inRoom} basketProjectId={basketProjectId} onChanged={replace} onClose={() => setDetail(null)}
          onAddToRoom={(c, e) => { setDetail(null); onAddToRoom(c, e); }} />
      )}
    </div>
  );
}

/** How a floor or wall product will look in the room (its pattern at its real size). */
function SurfaceSwatch({ e }: { e: ShopEntry }) {
  registerProductFinishes([{ ...e, shopKey: e.key, spec: e.spec }]);
  const src = swatchImage(productFinishKey(e.key));
  return <div className="shop-noimg big surface-swatch">{src ? <img src={src} alt="" /> : <span className="small muted">Pattern not available</span>}</div>;
}

/** The size one repeat of a product's pattern covers (plank, tile or sheet), as stated. */
function repeatSize(e: ShopEntry): [number, number] {
  const t = (e.spec?.surface ?? {}) as Record<string, unknown>;
  const n = (k: string) => (typeof t[k] === "number" ? (t[k] as number) : 0);
  if (n("plankW") && n("plankL")) return [n("plankW"), n("plankL")];
  if (n("w") && n("h")) return [n("w"), n("h")];
  if (n("sheet")) return [n("sheet"), n("sheetH") || n("sheet")];
  return [e.widthMm || 600, e.depthMm || e.heightMm || 600];
}

/**
 * How close the product's drawn texture is, and the way to make it closer: a texture from an image
 * the user may use (their photo of a sample, or the maker's texture file), at the size it covers.
 */
function TextureLine({ e, onChanged }: { e: ShopEntry; onChanged: (e: ShopEntry) => void }) {
  const [file, setFile] = useState<string | null>(null);
  const [size, setSize] = useState<[string, string]>(["", ""]);
  const [note, setNote] = useState("");
  const [err, setErr] = useState<string | null>(null);
  const keys = productFinishKeys(e.key, e.retailer, e.code);
  async function choose() {
    setErr(null);
    try {
      const f = await api.pickPhoto();
      if (!f) return;
      const [w, h] = repeatSize(e);
      setFile(f); setSize([String(w), String(h)]);
    } catch (x) { setErr(errorText(x)); }
  }
  async function save() {
    if (!file) return;
    try {
      const w = parseFloat(size[0]), h = parseFloat(size[1]);
      await api.textureSet(e.key, file, w, h, note);
      const url = await api.productImage(file);
      await setUserTexture(keys, url, w, h);
      setFile(null);
      onChanged(await api.shopGet(e.key));
    } catch (x) { setErr(errorText(x)); }
  }
  async function remove() {
    try { await api.textureRemove(e.key); clearUserTexture(keys); onChanged(await api.shopGet(e.key)); } catch (x) { setErr(errorText(x)); }
  }
  const label = e.textureConfidence === "verified" ? "Verified texture" : e.textureConfidence === "source-matched" ? "Source-matched texture" : "Approximate texture";
  return (
    <div className="small">
      <span className={`badge ${e.textureConfidence === "approximate" ? "warn" : "ok"}`}>{label}</span>{" "}
      <span className="muted">{e.textureNote}</span>
      {!file && (
        <div className="btn-row">
          <button className="btn small" onClick={choose}>{e.textureConfidence === "source-matched" ? "Change the image…" : "Use my own image of it…"}</button>
          {e.textureConfidence === "source-matched" && <button className="btn small" onClick={remove}>Go back to the drawn pattern</button>}
        </div>
      )}
      {file && (
        <div className="trade-form">
          <p className="small">Only use an image you're allowed to: your own photo of a sample (taken straight on, evenly lit), or a texture file from the maker. Say how much of the real surface it shows.</p>
          <label>Width it covers (mm)<input value={size[0]} onChange={(x) => setSize([x.target.value, size[1]])} inputMode="numeric" /></label>
          <label>Height it covers (mm)<input value={size[1]} onChange={(x) => setSize([size[0], x.target.value])} inputMode="numeric" /></label>
          <label>Where it's from<input value={note} onChange={(x) => setNote(x.target.value)} placeholder="e.g. my photo of the sample" /></label>
          <div className="btn-row"><button className="btn primary small" onClick={save}>Use this texture</button><button className="btn small" onClick={() => setFile(null)}>Cancel</button></div>
        </div>
      )}
      {err && <p className="error">{err}</p>}
    </div>
  );
}

function ShopDetail({ entry, versions, onVersion, pictures, inRoom, basketProjectId, onChanged, onClose, onAddToRoom }: {
  entry: ShopEntry; versions: ShopEntry[]; onVersion: (key: string) => void; pictures: boolean; inRoom?: boolean; basketProjectId?: number;
  onChanged: (e: ShopEntry) => void; onClose: () => void; onAddToRoom: (c: ProductConfig, e: ShopEntry) => void;
}) {
  const [scene, setScene] = useState<SceneView | null>(null);
  const [reading, setReading] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const toast = useToast();
  const e = entry;
  useEffect(() => {
    if (!e.config) { setScene(null); return; }
    let alive = true;
    designApi.productPreview(e.config).then((s) => alive && setScene(s)).catch(() => undefined);
    return () => { alive = false; };
  }, [e.key]); // eslint-disable-line react-hooks/exhaustive-deps
  // Opening a product reads its page once (picture and current price), if pictures are allowed.
  useEffect(() => {
    if (e.readAt || !pictures) return;
    setReading(true);
    api.shopRead(e.key).then(onChanged).catch(() => undefined).finally(() => setReading(false));
  }, [e.key]); // eslint-disable-line react-hooks/exhaustive-deps

  async function addToCatalogue() {
    setBusy(true);
    try {
      const p = await api.shopAdd(e.key);
      onChanged(await api.shopGet(e.key));
      toast(`${p.name} is in My Catalogue`);
    } catch (x) { setError(errorText(x)); }
    finally { setBusy(false); }
  }
  async function addToBasket() {
    if (!basketProjectId) return;
    setBusy(true);
    try {
      const p = await api.shopAdd(e.key);
      await api.addToBasket(basketProjectId, p.id, 1);
      onChanged(await api.shopGet(e.key));
      toast(`Added ${p.name} to the basket (not placed in the room)`);
    } catch (x) { setError(errorText(x)); }
    finally { setBusy(false); }
  }
  async function addToRoom() {
    setBusy(true);
    try {
      const p = await api.shopAdd(e.key);
      const fit = await api.catalogueCompat(p.id);
      if (!fit.config) { setError(fit.message); return; }
      onAddToRoom(fit.config, await api.shopGet(e.key));
    } catch (x) { setError(errorText(x)); }
    finally { setBusy(false); }
  }

  const s = e.spec;
  const yesNo = (v: string) => v;
  const rows: [string, string, string][] = [
    ["Width", e.widthMm ? `${e.widthMm} mm` : "", "width"],
    ["Height", e.heightMm ? `${e.heightMm} mm` : "", "height"],
    ["Depth", e.depthMm ? `${e.depthMm} mm` : "", "depth"],
    ["Colour", e.colour, "colour"],
  ];
  if (s.mounting) rows.push(["Stands on", s.mounting === "wall" ? "Hangs on the wall" : "The floor", "mounting"]);
  if (s.kind === "vanityUnit" || s.kind === "wardrobe" || s.kind.includes("Cabinet")) {
    if (s.drawers) rows.push(["Drawers", String(s.drawers), "drawers"]);
    if (s.doors) rows.push(["Doors", String(s.doors), "doors"]);
  } else if (s.drawers) rows.push(["Drawers", String(s.drawers), "drawers"]);
  if (s.basin) rows.push(["Basin", yesNo(s.basin === "inset" ? "Basin forms the top" : s.basin === "countertop" ? "Bowl on a top" : "None"), "basin"]);
  if (s.style && kindInfo(s.kind)?.styles) rows.push(["Type", kindInfo(s.kind).styles!.find(([v]) => v === s.style)?.[1] ?? s.style, "style"]);
  if (s.handle) rows.push(["Handles", s.handle === "none" ? "None (handleless)" : s.handle === "separate" ? "Not included (sold separately)" : s.handle === "knob" ? "Knobs" : s.handle === "cup" ? "Cup handles" : "Bar handles", "handle"]);
  if (e.material) rows.push(["Material", e.material, "material"]);

  const price = priceOf(e);
  return (
    <Modal title={e.name} onClose={onClose} huge>
      <div className="shopd">
        <div className="shopd-pics">
          <figure>
            {e.imageUrl && pictures ? <Thumb e={e} pictures={pictures} big /> : (
              <div className="shop-noimg big"><span className="small muted pad center">{reading ? "Loading the photo…" : `No photo available from ${e.retailer}. Use "Open on ${e.retailer}'s website" to see it there.`}</span></div>
            )}
            <figcaption className="small muted">
              {reading ? "Loading the photo from the retailer's page…"
                : e.imageUrl && pictures ? `Retailer's photo, shown from ${e.retailer}'s website (not saved).`
                : !pictures ? `Photos from ${e.retailer} are switched off in Suppliers.`
                : e.readProblem || "No photo yet."}
            </figcaption>
          </figure>
          <figure>
            {e.config ? <ProductPreview3D scene={scene} height={260} /> : e.fit === "surface" ? <SurfaceSwatch e={e} /> : <div className="shop-noimg big"><span className="small muted">{e.fitMessage}</span></div>}
            <figcaption className="small muted">{e.fit === "surface" ? "How it will look on the floor or walls: the pattern is drawn from its real plank or tile size and its colour name (not the retailer's own image)." : e.config ? "How it will look in the room: generated from the product's details (not a model supplied by the retailer). Drag to turn it." : "Can't be shown in the room yet."}</figcaption>
          </figure>
        </div>
        <div className="shopd-info">
          <p className="shopb-retailer">{e.retailer} · code {e.code}</p>
          <p className="big-price">{price ? money(price) : "Price not shown"} <PriceBadge s={e.priceStatus} /></p>
          <p className="muted small">
            {e.priceStatus ? priceLine(e.priceStatus, e.retailer) : price ? `Price seen on ${dateText(e.checkedOn)}. Prices change; check before quoting.` : "The retailer's page didn't show a UK price when checked."}
            {e.availability && <> · {e.availability}</>}
          </p>
          <CheckHistory productKey={e.key} refresh={e.readAt} />
          <ManualCheck productKey={e.key} retailer={e.retailer} onDone={onChanged} />
          {e.fit !== "surface" && (
            <p className="small">
              <span className={`badge ${e.modelConfidence === "approximation" ? "warn" : "ok"}`}>
                {e.modelConfidence === "verified" ? "Verified model" : e.modelConfidence === "specification" ? "Specification-based model" : "Approximate model"}
              </span>{" "}
              <span className="muted">{e.modelConfidence === "specification" ? "Drawn to the retailer's stated sizes and options; not from the maker's own 3D files." : e.modelConfidence === "approximation" ? `Approximate: ${e.modelNote}.` : "From the maker's own 3D files."}</span>
            </p>
          )}
          {e.textureConfidence && <TextureLine e={e} onChanged={onChanged} />}
          {versions.length > 1 && (
            <div className="shopd-versions">
              <span className="small muted">Versions sold:</span>
              <div className="chips">
                {versions.map((v) => (
                  <button key={v.key} className={`chip ${v.key === e.key ? "on" : ""}`} onClick={() => onVersion(v.key)} aria-pressed={v.key === e.key}>{v.variantLabel || v.name}</button>
                ))}
              </div>
            </div>
          )}
          <p>{e.summary}</p>
          <table className="shopd-table">
            <tbody>
              {rows.map(([label, value, field]) => {
                const st = s.status[field] ?? (value ? "verified" : "missing");
                const [text, cls] = STATUS[st] ?? ["", ""];
                return (
                  <tr key={label}>
                    <th>{label}</th>
                    <td>{value || "—"}</td>
                    <td>{text && <span className={`st ${cls}`}>{text}</span>}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
          {(e.fitNotes.length > 0 || e.note) && (
            <ul className="cap-notes">
              {e.note && <li>{e.note}</li>}
              {e.fitNotes.map((n, i) => <li key={i}>{n}</li>)}
            </ul>
          )}
          {e.accessories.length > 0 && (
            <div className="acc-list">
              <h4>What comes with it</h4>
              <ul>
                {e.accessories.map((a) => (
                  <li key={a.part} className={`acc ${a.status}`}>
                    <strong>{a.part}</strong> <span className="acc-st">{a.status === "included" ? "Included" : a.status === "separate" ? "Buy separately" : "Not stated"}</span>
                    <span className="muted small"> {a.note}</span>
                  </li>
                ))}
              </ul>
            </div>
          )}
          <p className={`small compat ${e.fit}`}>{e.fitMessage}</p>
          {error && <p className="problem">{error}</p>}
          <div className="shopd-actions">
            {e.config && <button className="btn primary" disabled={busy} onClick={addToRoom} title="Puts it in the room design so you can position it. It isn't added to the basket.">{inRoom ? "Add to Room" : "Add to a Room…"}</button>}
            {basketProjectId && <button className="btn" disabled={busy} onClick={addToBasket} title="Adds it to this project's basket and total. It isn't placed in the room."><Icon name="cart" size={15} /> Add to Basket</button>}
            {e.catalogueId
              ? <span className="badge ok"><Icon name="check" size={12} /> In My Catalogue</span>
              : <button className="btn" disabled={busy} onClick={addToCatalogue}>Add to My Catalogue</button>}
            <button className="btn" onClick={() => api.openUrl(e.url).catch((x) => setError(errorText(x)))}><Icon name="link" size={15} /> Open on {e.retailer}'s website</button>
          </div>
          <p className="muted small">Details checked on {e.retailer}'s product page on {dateText(e.checkedOn)}.</p>
        </div>
      </div>
    </Modal>
  );
}
