import { useEffect, useMemo, useState } from "react";
import { api, Candidate, Captured, Compatibility, errorText, money, Product, ProductInput, RoomInfo, Supplier } from "../api";
import { Modal } from "./Modal";
import { ProductImage } from "./ProductImage";
import { useToast } from "./Toast";

const STATUS: Record<string, [string, string]> = {
  found: ["Found on the page", "st-found"],
  guessed: ["Please check", "st-guessed"],
  missing: ["Not on the page", "st-missing"],
};

function Field({ label, status, children }: { label: string; status?: string; children: React.ReactNode }) {
  const [text, cls] = STATUS[status ?? ""] ?? ["", ""];
  return (
    <label className="cap-field">
      <span className="cap-label">{label}{text && <span className={`st ${cls}`}>{text}</span>}</span>
      {children}
    </label>
  );
}

type Diff = { key: keyof ProductInput; label: string; stored: string; incoming: string };

/**
 * A product page the user chose in the Shop window: check the details, then add it to My
 * Catalogue. If it's already there, only the details the user ticks are updated, so their own
 * edits are never overwritten.
 */
export function CaptureDialog({ captured, onClose }: { captured: Captured; onClose: () => void }) {
  const [cand, setCand] = useState<Candidate | null>(null);
  const [rooms, setRooms] = useState<RoomInfo[]>([]);
  const [suppliers, setSuppliers] = useState<Supplier[]>([]);
  const [existing, setExisting] = useState<Product | null>(null);
  const [ticks, setTicks] = useState<Record<string, boolean>>({});
  const [done, setDone] = useState<{ product: Product; compat: Compatibility; updated: boolean } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const toast = useToast();

  useEffect(() => {
    Promise.all([api.captureCandidate(captured), api.taxonomy(), api.listRetailers()])
      .then(([c, t, s]) => { setCand(c); setRooms(t); setSuppliers(s); })
      .catch((e) => setError(errorText(e)));
  }, [captured]);
  // Already in the catalogue (same code or same link)?
  useEffect(() => {
    const d = cand?.duplicate;
    if (!d?.productId || d.kind === "variant") { setExisting(null); return; }
    api.getProduct(d.productId).then(setExisting).catch(() => setExisting(null));
  }, [cand?.duplicate?.productId]); // eslint-disable-line react-hooks/exhaustive-deps

  const set = (patch: Partial<ProductInput>, field?: string) =>
    setCand((c) => (c ? { ...c, input: { ...c.input, ...patch }, fieldStatus: field ? { ...c.fieldStatus, [field]: "found" } : c.fieldStatus } : c));
  const shop = suppliers.find((s) => s.name === cand?.input.retailer);

  const diffs: Diff[] = useMemo(() => {
    if (!existing || !cand) return [];
    const i = cand.input;
    const price = i.price ? `£${i.price}` : "";
    const rows: Diff[] = [
      { key: "price", label: "Price", stored: existing.pricePence ? money(existing.pricePence) : "", incoming: price },
      { key: "name", label: "Name", stored: existing.name, incoming: i.name },
      { key: "colour", label: "Colour", stored: existing.colour, incoming: i.colour },
      { key: "material", label: "Material", stored: existing.material, incoming: i.material },
      { key: "imageUrl", label: "Picture", stored: existing.imageUrl ? "Picture link" : "", incoming: i.imageUrl ? "Picture link" : "" },
      { key: "availability", label: "Availability", stored: existing.availability, incoming: i.availability ?? "" },
      { key: "widthMm", label: "Width", stored: existing.widthMm ? `${existing.widthMm} mm` : "", incoming: i.widthMm ? `${i.widthMm} mm` : "" },
      { key: "heightMm", label: "Height", stored: existing.heightMm ? `${existing.heightMm} mm` : "", incoming: i.heightMm ? `${i.heightMm} mm` : "" },
      { key: "depthMm", label: "Depth", stored: existing.depthMm ? `${existing.depthMm} mm` : "", incoming: i.depthMm ? `${i.depthMm} mm` : "" },
    ];
    return rows.filter((r) => r.incoming && r.incoming !== r.stored);
  }, [existing, cand]);
  // Changed price, and anything you hadn't filled in, are ticked to start with.
  useEffect(() => {
    setTicks(Object.fromEntries(diffs.map((d) => [d.key, d.key === "price" || d.key === "availability" || !d.stored])));
  }, [diffs.length]); // eslint-disable-line react-hooks/exhaustive-deps

  async function finish(product: Product, updated: boolean) {
    const compat = await api.catalogueCompat(product.id);
    setDone({ product, compat, updated });
    toast(updated ? `Updated ${product.name}` : `Added ${product.name} to My Catalogue`);
  }
  async function add() {
    if (!cand) return;
    setBusy(true);
    try {
      const r = await api.commitCandidates([cand], "skip");
      if (r.failed.length) { setError(r.failed[0].message); return; }
      const found = await api.listProducts({ retailer: cand.input.retailer, category: null, query: cand.input.code, sort: "newest", roomType: null, includeShared: false, verification: null });
      const p = found.find((x) => x.code === cand.input.code.trim()) ?? found[0];
      if (p) await finish(p, false); else onClose();
    } catch (e) { setError(errorText(e)); }
    finally { setBusy(false); }
  }
  async function update() {
    if (!cand || !existing) return;
    setBusy(true);
    try {
      const i = cand.input;
      const keep: ProductInput = {
        id: existing.id, retailer: existing.retailer, category: existing.category, name: existing.name, code: existing.code,
        description: existing.description, widthMm: existing.widthMm, heightMm: existing.heightMm, depthMm: existing.depthMm,
        price: existing.pricePence ? (existing.pricePence / 100).toFixed(2) : "", imageFile: existing.imageFile, productUrl: existing.productUrl || i.productUrl,
        colour: existing.colour, finish: existing.finish, lastVerified: existing.lastVerified, modelRef: existing.modelRef, roomTypes: existing.roomTypes as ProductInput["roomTypes"],
        material: existing.material, verification: existing.verification, imageRights: existing.imageRights, source: existing.source,
        sourceNote: existing.sourceNote, currency: "GBP", imageUrl: existing.imageUrl, availability: existing.availability,
      };
      for (const d of diffs) if (ticks[d.key]) (keep as unknown as Record<string, unknown>)[d.key] = i[d.key];
      // A changed price needs checking again.
      if (ticks.price) keep.verification = "needs_checking";
      const p = await api.saveProduct(keep);
      await finish(p, true);
    } catch (e) { setError(errorText(e)); }
    finally { setBusy(false); }
  }

  if (done) {
    const ok = done.compat.status === "generated";
    return (
      <Modal title={done.updated ? "Product updated" : "Added to My Catalogue"} onClose={onClose}>
        <div className="form">
          <p><strong>{done.product.name}</strong> ({done.product.retailer}, {done.product.code})</p>
          <p className={ok ? "ok-box" : "notice"}>{done.compat.message}</p>
          {ok && <p className="muted small">To put it in a room: open a project, go to <strong>Room design → Add products → From My Catalogue</strong>.</p>}
          {done.compat.status === "needs-sizes" && <p className="muted small">Add its sizes in My Catalogue (open the product, then Edit).</p>}
          <footer className="modal-foot"><button className="btn primary" onClick={onClose}>Done</button></footer>
        </div>
      </Modal>
    );
  }

  const st = (k: string) => cand?.fieldStatus[k];
  const allCats = rooms.flatMap((r) => r.categories.map((c) => ({ room: r.id, roomLabel: r.label, cat: c })));
  return (
    <Modal title="Add this product to My Catalogue?" onClose={onClose} huge>
      {!cand ? <div className="pad">{error ? <p className="problem">{error}</p> : <p className="muted">Reading the page…</p>}</div> : (
        <div className="capture">
          <div className="cap-left">
            <ProductImage file="" url={cand.input.imageUrl} allowUrl={shop?.showPictures ?? true} size={60} className="cap-img" />
            <p className="muted small">{cand.input.imageUrl ? (shop?.showPictures === false ? `Pictures from ${shop.name} are switched off.` : `Picture shown from ${cand.input.retailer || "the retailer"}'s website. It isn't saved, only its address.`) : "The page didn't give a picture."}</p>
            <button className="link small" onClick={() => api.openUrl(cand.input.productUrl)}>Open the page in your web browser</button>
            {cand.input.availability && <p className="small">Availability on the page: <strong>{cand.input.availability}</strong></p>}
            {cand.notes.length > 0 && <ul className="cap-notes">{cand.notes.map((n, i) => <li key={i}>{n}</li>)}</ul>}
          </div>
          <div className="cap-right">
            {existing && (
              <div className="cap-existing">
                <h4>Already in My Catalogue</h4>
                <p className="muted small">Tick what you'd like to update from the page. Everything else you've entered stays as it is.</p>
                {diffs.length === 0 ? <p className="small">Nothing on the page is different from what's stored.</p> : (
                  <table className="cap-diff">
                    <thead><tr><th></th><th>Detail</th><th>Stored</th><th>On the page now</th></tr></thead>
                    <tbody>{diffs.map((d) => (
                      <tr key={d.key}>
                        <td><input type="checkbox" checked={!!ticks[d.key]} onChange={(e) => setTicks((t) => ({ ...t, [d.key]: e.target.checked }))} aria-label={`Update ${d.label}`} /></td>
                        <td>{d.label}</td><td className="muted">{d.stored || "—"}</td><td><strong>{d.incoming}</strong></td>
                      </tr>
                    ))}</tbody>
                  </table>
                )}
              </div>
            )}
            {!existing && (
              <>
                <Field label="Name" status={st("name")}><input className="input" value={cand.input.name} onChange={(e) => set({ name: e.target.value }, "name")} /></Field>
                <div className="grid3">
                  <Field label="Retailer" status={st("retailer")}>
                    <select className="input" value={cand.input.retailer} onChange={(e) => set({ retailer: e.target.value }, "retailer")}>
                      <option value="">Choose…</option>
                      {suppliers.map((s) => <option key={s.name}>{s.name}</option>)}
                    </select>
                  </Field>
                  <Field label="Product code" status={st("code")}><input className="input" value={cand.input.code} onChange={(e) => set({ code: e.target.value }, "code")} /></Field>
                  <Field label="Price (£)" status={st("price")}><input className="input" inputMode="decimal" value={cand.input.price} placeholder="Not shown" onChange={(e) => set({ price: e.target.value }, "price")} /></Field>
                </div>
                <div className="grid3">
                  <Field label="Width (mm)" status={st("width")}><input className="input" inputMode="numeric" value={cand.input.widthMm || ""} onChange={(e) => set({ widthMm: Math.round(Number(e.target.value) || 0) }, "width")} /></Field>
                  <Field label="Height (mm)" status={st("height")}><input className="input" inputMode="numeric" value={cand.input.heightMm || ""} onChange={(e) => set({ heightMm: Math.round(Number(e.target.value) || 0) }, "height")} /></Field>
                  <Field label="Depth (mm)" status={st("depth")}><input className="input" inputMode="numeric" value={cand.input.depthMm || ""} onChange={(e) => set({ depthMm: Math.round(Number(e.target.value) || 0) }, "depth")} /></Field>
                </div>
                <div className="grid3">
                  <Field label="Colour" status={st("colour")}><input className="input" value={cand.input.colour} onChange={(e) => set({ colour: e.target.value }, "colour")} /></Field>
                  <Field label="Finish" status={st("finish")}><input className="input" value={cand.input.finish} onChange={(e) => set({ finish: e.target.value }, "finish")} /></Field>
                  <Field label="Material" status={st("material")}><input className="input" value={cand.input.material} onChange={(e) => set({ material: e.target.value }, "material")} /></Field>
                </div>
                <Field label="What it is" status={st("category")}>
                  <select className="input" value={`${cand.input.roomTypes[0] ?? ""}|${cand.input.category}`}
                    onChange={(e) => { const [r, c] = e.target.value.split("|"); set({ category: c, roomTypes: r ? [r as ProductInput["roomTypes"][number]] : [] }, "category"); }}>
                    <option value={`${cand.input.roomTypes[0] ?? ""}|${cand.input.category}`}>{cand.input.category || "Choose…"}</option>
                    {rooms.map((r) => (
                      <optgroup key={r.id} label={r.label}>
                        {allCats.filter((x) => x.room === r.id).map((x) => <option key={`${x.room}|${x.cat}`} value={`${x.room}|${x.cat}`}>{x.cat}</option>)}
                      </optgroup>
                    ))}
                  </select>
                </Field>
                <p className="muted small">Everything added from a web page is marked <strong>Needs checking</strong> until you confirm it against the page.</p>
              </>
            )}
            {cand.duplicate?.kind === "variant" && <p className="notice small">{cand.duplicate.message}</p>}
            {cand.errors.length > 0 && !existing && cand.errors.map((e, i) => <p key={i} className="problem small">{e}</p>)}
            {error && <p className="problem">{error}</p>}
          </div>
        </div>
      )}
      <footer className="modal-foot pad">
        <span className="spacer" />
        <button className="btn" onClick={onClose}>Cancel</button>
        {existing
          ? <button className="btn primary" disabled={busy || !diffs.some((d) => ticks[d.key])} onClick={update}>Update the ticked details</button>
          : <button className="btn primary" disabled={busy || !cand} onClick={add}>Add to My Catalogue</button>}
      </footer>
    </Modal>
  );
}

/** "Use this page for a category": remember a retailer page for one of the app's categories. */
export function LinkDialog({ captured, onClose }: { captured: Captured; onClose: () => void }) {
  const [rooms, setRooms] = useState<RoomInfo[]>([]);
  const [suppliers, setSuppliers] = useState<Supplier[]>([]);
  const [value, setValue] = useState("");
  const [error, setError] = useState<string | null>(null);
  const toast = useToast();
  useEffect(() => { Promise.all([api.taxonomy(), api.listRetailers()]).then(([t, s]) => { setRooms(t); setSuppliers(s); }).catch(() => undefined); }, []);
  const host = (() => { try { return new URL(captured.url).hostname.toLowerCase(); } catch { return ""; } })();
  const retailer = suppliers.find((s) => s.hosts.some((h) => host === h || host.endsWith(`.${h}`)));
  async function save() {
    if (!retailer) return;
    const [room, cat] = value.split("|");
    try {
      await api.saveRetailerLink(retailer.name, room, cat, captured.url);
      window.dispatchEvent(new Event("h3d-links-changed"));
      toast(`Saved: ${retailer.name} → ${cat}`);
      onClose();
    } catch (e) { setError(errorText(e)); }
  }
  return (
    <Modal title="Use this page for a category" onClose={onClose}>
      <div className="form">
        <p className="small"><strong>{captured.title || captured.url}</strong></p>
        {!retailer ? <p className="problem">This page isn't on a retailer's website the app knows. Add the retailer under My Catalogue → Suppliers first.</p> : (
          <label>Which {retailer.name} category is this page?
            <select className="input" value={value} onChange={(e) => setValue(e.target.value)}>
              <option value="">Choose…</option>
              {rooms.map((r) => (
                <optgroup key={r.id} label={r.label}>
                  {r.categories.map((c) => <option key={c} value={`${r.id}|${c}`}>{c}</option>)}
                </optgroup>
              ))}
            </select>
          </label>
        )}
        <p className="muted small">Next time you pick that category in Shop Products, this page opens.</p>
        {error && <p className="problem">{error}</p>}
        <footer className="modal-foot">
          <button className="btn" onClick={onClose}>Cancel</button>
          <button className="btn primary" disabled={!retailer || !value} onClick={save}>Save</button>
        </footer>
      </div>
    </Modal>
  );
}
