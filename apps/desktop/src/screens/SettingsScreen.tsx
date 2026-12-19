import { useEffect, useMemo, useState } from "react";
import { api, errorText, TradeImportReport, TradePreview, TradeRow } from "../api";
import { Icon } from "../components/Icon";

const HOWDENS = "https://www.howdens.com/";
const money = (p: number) => `£${(p / 100).toFixed(2)}`;
const store = {
  get: (k: string, d: string) => { try { return localStorage.getItem(k) ?? d; } catch { return d; } },
  set: (k: string, v: string) => { try { localStorage.setItem(k, v); } catch { /* not kept */ } },
};

export function SettingsScreen() {
  return (
    <div className="page narrow">
      <h1>Settings</h1>
      <h2 className="section-title">Retailer accounts</h2>
      <div className="card">
        <h3>Howdens</h3>
        <HowdensAccount />
      </div>
      <div className="card">
        <h3>B&Q, IKEA and Wickes</h3>
        <p className="small">These retailers show the same prices to everyone, so no account is needed. Their prices are checked by Smart Check (see Help & about).</p>
      </div>
    </div>
  );
}

/** Howdens: the real website in its own window, and the user's own prices copied or imported from it. */
function HowdensAccount() {
  const [account, setAccount] = useState(() => store.get("h3d.howdens.account", ""));
  const [accounts, setAccounts] = useState<{ accounts: string[]; chosen: string }>({ accounts: [], chosen: "" });
  const [incVat, setIncVat] = useState(() => store.get("h3d.howdens.incVat", "0") === "1");
  const [vat, setVat] = useState(() => store.get("h3d.howdens.vat", "20"));
  const [text, setText] = useState("");
  const [preview, setPreview] = useState<TradePreview | null>(null);
  const [rows, setRows] = useState<TradeRow[]>([]);
  const [msg, setMsg] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const pct = () => { const v = parseFloat(vat); return isFinite(v) && v >= 0 ? v : 0; };

  const reload = () => {
    api.tradeAccounts().then(setAccounts).catch(() => undefined);
    api.tradePricesList().then(setRows).catch(() => undefined);
  };
  useEffect(reload, []);

  // Read what was pasted as soon as it's there, so the user sees what will be kept before saving.
  useEffect(() => {
    if (!text.trim()) { setPreview(null); return; }
    const t = setTimeout(() => {
      api.tradePreviewText(text, account).then((p) => {
        setPreview(p);
        if (p.vatHint) setIncVat(p.vatHint === "including");
      }).catch((e) => setErr(errorText(e)));
    }, 250);
    return () => clearTimeout(t);
  }, [text, account]);

  function done(r: TradeImportReport) {
    store.set("h3d.howdens.account", account);
    store.set("h3d.howdens.incVat", incVat ? "1" : "0");
    store.set("h3d.howdens.vat", vat);
    setErr(null);
    setMsg(`${r.matched.length} price${r.matched.length === 1 ? "" : "s"} kept for ${r.account || "your account"}`
      + (r.usedForQuotes ? ", and used in quotes." : `. Quotes still use ${accounts.chosen || "another account"}'s prices; choose below to switch.`)
      + (r.unknown.length ? ` ${r.unknown.length} code${r.unknown.length === 1 ? " isn't" : "s aren't"} in the catalogue (${r.unknown.slice(0, 6).join(", ")}${r.unknown.length > 6 ? "…" : ""}).` : "")
      + (r.noPrice.length ? ` ${r.noPrice.length} had no price that could be read (${r.noPrice.slice(0, 4).join(", ")}).` : ""));
    reload();
  }
  async function keepPasted() {
    try { done(await api.tradeImportText(text, account, incVat, pct())); setText(""); setPreview(null); }
    catch (e) { setErr(errorText(e)); setMsg(null); }
  }
  async function fromFile() {
    try { const f = await api.pickImportFile(); if (!f) return; done(await api.tradeImportFile(f.path, account, incVat, pct())); }
    catch (e) { setErr(errorText(e)); setMsg(null); }
  }
  async function useFor(a: string) {
    try { const n = await api.tradeUseAccount(a, pct()); setMsg(`Quotes now use ${a || "your account"}'s ${n} price${n === 1 ? "" : "s"}.`); setErr(null); reload(); }
    catch (e) { setErr(errorText(e)); }
  }

  const usable = preview?.rows.filter((r) => r.name && r.pricePence) ?? [];
  return (
    <>
      <p className="small">Howdens shows trade prices only to signed-in trade customers. Open Howdens' real website here, sign in there as usual, find your products, then copy their codes and prices back into the app.</p>
      <ol className="steps-list small">
        <li><b>Open Howdens.</b> It opens in its own window. You sign in on Howdens' own page; this app never sees or keeps your password, and the window forgets the sign-in when you close it.</li>
        <li><b>Copy a price.</b> On a product, your basket or a quote, select the product code and price (or several lines) and press <kbd>Ctrl</kbd>+<kbd>C</kbd>.</li>
        <li><b>Paste it below</b> with <kbd>Ctrl</kbd>+<kbd>V</kbd>. The app finds the codes, matches them to its Howdens products and shows what it will keep before anything is saved.</li>
      </ol>
      <div className="btn-row">
        <button className="btn primary" onClick={() => api.howdensOpenWindow().catch((e) => setErr(errorText(e)))}><Icon name="open" size={15} /> Open Howdens</button>
        <button className="btn" onClick={() => api.openUrl(HOWDENS).catch((e) => setErr(errorText(e)))}><Icon name="link" size={15} /> Open in my web browser instead</button>
      </div>

      <div className="trade-form">
        <label>Account or depot these prices are for
          <input value={account} onChange={(e) => setAccount(e.target.value)} placeholder="e.g. Paisley depot" list="howdens-accounts" />
          <datalist id="howdens-accounts">{accounts.accounts.map((a) => <option key={a} value={a} />)}</datalist>
        </label>
        <div className="seg small">
          <span>Prices copied are</span>
          <label className="check"><input type="radio" checked={!incVat} onChange={() => setIncVat(false)} /> excluding VAT</label>
          <label className="check"><input type="radio" checked={incVat} onChange={() => setIncVat(true)} /> including VAT</label>
          {preview?.vatHint && <span className="muted">(the copied text says {preview.vatHint} VAT)</span>}
        </div>
        {!incVat && <label>VAT rate to add for quotes (%)<input value={vat} onChange={(e) => setVat(e.target.value)} inputMode="decimal" /></label>}
        <textarea value={text} onChange={(e) => setText(e.target.value)}
          placeholder={"Paste here (Ctrl+V) what you copied from Howdens, e.g.\nProduct code: RKC8272   £98.00\nor lines from a quote: RKC8272  Base cabinet 1000mm  2  98.00"} />
      </div>
      {preview && (
        preview.rows.length === 0
          ? <p className="small error">No Howdens product codes (three letters and four numbers, like RKC8272) were found in what was pasted. Copy the part of the page that shows the code as well as the price.</p>
          : <table className="q-table">
              <thead><tr><th>Code</th><th>Product</th><th>Price copied</th><th>Kept now for this account</th></tr></thead>
              <tbody>{preview.rows.map((r) => (
                <tr key={r.code}>
                  <td className="mono">{r.code}</td>
                  <td>{r.name || <span className="muted">Not in the catalogue, so it can't be kept</span>}</td>
                  <td>{r.pricePence ? money(r.pricePence) : <span className="muted">No price found</span>}</td>
                  <td>{r.currentPence ? money(r.currentPence) : <span className="muted">—</span>}</td>
                </tr>))}
              </tbody>
            </table>
      )}
      <div className="btn-row">
        <button className="btn primary" disabled={usable.length === 0} onClick={keepPasted}>
          {usable.length ? `Keep ${usable.length} price${usable.length === 1 ? "" : "s"}` : "Keep prices"}
        </button>
        <button className="btn" onClick={fromFile}>Import a quote or price list (CSV or Excel)…</button>
      </div>
      {msg && <p className="small ok-text">{msg}</p>}
      {err && <p className="small error">{err}</p>}

      {accounts.accounts.length > 1 && (
        <label className="small">Prices used in quotes
          <select value={accounts.chosen} onChange={(e) => useFor(e.target.value)}>
            {accounts.accounts.map((a) => <option key={a} value={a}>{a || "Your account"}</option>)}
          </select>
        </label>
      )}
      <KeptPrices rows={rows} vat={pct()} onChanged={reload} onError={setErr} />
      <p className="muted small">Prices are kept separately for each account or depot, with the date they were copied; after 90 days they show as outdated until you copy them again. Automatic Howdens price checks aren't possible: Howdens has no public price service and doesn't allow its website to be read by programs. If Howdens ever offers an approved connection, prices can come from it into this same list.</p>
    </>
  );
}

function KeptPrices({ rows, vat, onChanged, onError }: { rows: TradeRow[]; vat: number; onChanged: () => void; onError: (e: string) => void }) {
  const [q, setQ] = useState("");
  const [edit, setEdit] = useState<{ key: string; account: string; value: string } | null>(null);
  const shown = useMemo(() => {
    const t = q.trim().toLowerCase();
    return t ? rows.filter((r) => `${r.code} ${r.name} ${r.account}`.toLowerCase().includes(t)) : rows;
  }, [rows, q]);
  if (rows.length === 0) return <p className="muted small">No Howdens prices kept yet.</p>;
  async function save(r: TradeRow) {
    if (!edit) return;
    try { await api.tradePriceSet(r.code, edit.value, r.account, r.includesVat, r.vatPercent ?? vat); setEdit(null); onChanged(); }
    catch (e) { onError(errorText(e)); }
  }
  return (
    <>
      <div className="row-between"><h4>Your Howdens prices ({rows.length})</h4><input className="search-small" value={q} onChange={(e) => setQ(e.target.value)} placeholder="Find a code or product" /></div>
      <div className="table-scroll">
        <table className="q-table">
          <thead><tr><th>Code</th><th>Product</th><th>Account</th><th>Price</th><th>Copied on</th><th>Status</th><th /></tr></thead>
          <tbody>{shown.slice(0, 300).map((r) => (
            <tr key={`${r.productKey}|${r.account}`}>
              <td className="mono">{r.code}</td>
              <td>{r.name}</td>
              <td>{r.account || "Your account"}{r.usedForQuotes && <span className="badge ok gap-left">in quotes</span>}</td>
              <td>{edit?.key === r.productKey && edit.account === r.account
                ? <span className="inline-edit"><input autoFocus value={edit.value} onChange={(e) => setEdit({ ...edit, value: e.target.value })} onKeyDown={(e) => { if (e.key === "Enter") void save(r); if (e.key === "Escape") setEdit(null); }} /><button className="btn small" onClick={() => save(r)}>Save</button></span>
                : <>{money(r.pricePence)} <span className="muted">{r.includesVat ? "inc VAT" : "ex VAT"}</span></>}</td>
              <td>{r.checkedAt.slice(0, 10)}</td>
              <td><span className={`badge ${r.status === "confirmed" ? "ok" : "warn"}`}>{r.status === "confirmed" ? "Confirmed" : "Outdated"}</span></td>
              <td className="nowrap">
                <button className="btn small" onClick={() => setEdit({ key: r.productKey, account: r.account, value: (r.pricePence / 100).toFixed(2) })}>Update</button>
                <button className="btn small" title="Forget this price" onClick={() => api.tradePriceRemove(r.productKey, r.account).then(onChanged).catch((e) => onError(errorText(e)))}><Icon name="trash" size={14} /></button>
              </td>
            </tr>))}
          </tbody>
        </table>
      </div>
    </>
  );
}
