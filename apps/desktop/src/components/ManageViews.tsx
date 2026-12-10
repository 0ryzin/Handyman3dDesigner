import { useCallback, useEffect, useState } from "react";
import { api, dateText, errorText, money, Product, Supplier } from "../api";
import { useSuppliers } from "./hooks";
import { useToast } from "./Toast";

function recheckReason(p: Product): string {
  if (p.verification !== "verified") return "Needs checking";
  if (!p.lastVerified) return "Price never dated";
  return `Price last checked ${p.priceAgeDays ?? "?"} days ago`;
}

/** Products whose details are unchecked or whose price is old. Open the retailer page, compare, then confirm. */
export function RecheckList({ onChanged, onOpen }: { onChanged: () => void; onOpen: (p: Product) => void }) {
  const [items, setItems] = useState<Product[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [sel, setSel] = useState<Set<number>>(new Set());
  const toast = useToast();
  const load = useCallback(() => { api.recheckList().then(setItems).catch((e) => setError(errorText(e))); }, []);
  useEffect(load, [load]);

  async function confirm() {
    try {
      await api.confirmProducts(Array.from(sel), null);
      toast(`${sel.size} marked as checked today`);
      setSel(new Set()); load(); onChanged();
    } catch (e) { setError(errorText(e)); }
  }
  async function view(p: Product) {
    try { await api.openUrl(p.productUrl); } catch (e) { setError(errorText(e)); }
  }
  if (!items) return <p className="muted pad">Loading…</p>;
  return (
    <div className="manage">
      <p className="muted">Open each retailer page and compare the price and details with what is stored here. Tick the ones that are right and press the button; to correct a price, open the product. The app never checks prices by itself.</p>
      {error && <p className="error">{error}</p>}
      {items.length === 0 ? <p className="pad">Everything has been checked recently.</p> : (
        <>
          <div className="cat-actions">
            <button className="btn sm" onClick={() => setSel(new Set(items.map((i) => i.id)))}>Tick all</button>
            <button className="btn sm" onClick={() => setSel(new Set())}>Untick all</button>
            <button className="btn sm primary" disabled={sel.size === 0} onClick={confirm}>Mark {sel.size} as checked today</button>
          </div>
          <ul className="recheck-list">
            {items.map((p) => (
              <li key={p.id}>
                <input type="checkbox" aria-label={`Select ${p.name}`} checked={sel.has(p.id)}
                  onChange={() => setSel((s) => { const n = new Set(s); if (n.has(p.id)) n.delete(p.id); else n.add(p.id); return n; })} />
                <button className="link" onClick={() => onOpen(p)}>{p.name}</button>
                <span className="muted small">{p.retailer} · {p.code} · {money(p.pricePence)} · {recheckReason(p)}{p.lastVerified ? ` (${dateText(p.lastVerified)})` : ""}</span>
                <span className="spacer" />
                <button className="btn sm" disabled={!p.productUrl} onClick={() => view(p)}>View Product</button>
              </li>
            ))}
          </ul>
        </>
      )}
    </div>
  );
}

/** Products that look like the same thing entered twice, or colour/size variants of one product. */
export function DuplicatesView({ onOpen }: { onOpen: (p: Product) => void }) {
  const [groups, setGroups] = useState<{ kind: string; products: Product[] }[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => { api.catalogueDuplicates().then(setGroups).catch((e) => setError(errorText(e))); }, []);
  if (error) return <p className="error pad">{error}</p>;
  if (!groups) return <p className="muted pad">Loading…</p>;
  const label = (k: string) => k === "variant" ? "Possible variants of one product" : "Same web link";
  return (
    <div className="manage">
      {groups.length === 0 ? <p className="pad">No possible duplicates found.</p> : groups.map((g, i) => (
        <section key={i} className="dup-group">
          <h3>{label(g.kind)}</h3>
          <ul>{g.products.map((p) => (
            <li key={p.id}><button className="link" onClick={() => onOpen(p)}>{p.name}</button>
              <span className="muted small"> · {p.retailer} · {p.code} · {p.colour || "no colour"} · {money(p.pricePence)}</span></li>
          ))}</ul>
        </section>
      ))}
    </div>
  );
}

/** The supplier list: built-in retailers can't be removed; others can be added for manufacturers or other permitted sources. */
export function SuppliersView() {
  const { suppliers, reload } = useSuppliers();
  const [name, setName] = useState("");
  const [hosts, setHosts] = useState("");
  const [kind, setKind] = useState("retailer");
  const [error, setError] = useState<string | null>(null);
  const toast = useToast();

  async function add() {
    try { await api.saveRetailer(name, hosts, "", kind); setName(""); setHosts(""); setError(null); reload(); toast("Supplier added"); }
    catch (e) { setError(errorText(e)); }
  }
  async function remove(s: Supplier) {
    try { await api.deleteRetailer(s.name); reload(); } catch (e) { setError(errorText(e)); }
  }
  return (
    <div className="manage">
      <p className="muted">Suppliers are the shops and manufacturers your products come from. Add one when you want to keep products from another permitted source. A web address makes links from that site recognised automatically.</p>
      <ul className="recheck-list">
        {suppliers.map((s) => (
          <li key={s.name}><strong>{s.name}</strong>
            <span className="muted small">{s.kind} · {s.hosts.join(", ") || "no web address"}{s.builtin ? " · built in" : ""}</span>
            <span className="spacer" />
            {!s.builtin && <button className="btn sm danger" onClick={() => remove(s)}>Remove</button>}
          </li>
        ))}
      </ul>
      <div className="grid3">
        <label>Name<input className="input" value={name} onChange={(e) => setName(e.target.value)} /></label>
        <label>Web address <span className="muted small">(e.g. example.co.uk)</span><input className="input" value={hosts} onChange={(e) => setHosts(e.target.value)} /></label>
        <label>Type
          <select className="input" value={kind} onChange={(e) => setKind(e.target.value)}>
            <option value="retailer">Retailer</option><option value="manufacturer">Manufacturer</option><option value="other">Other</option>
          </select>
        </label>
      </div>
      {error && <p className="error">{error}</p>}
      <button className="btn primary" disabled={!name.trim()} onClick={add}>Add supplier</button>
    </div>
  );
}
