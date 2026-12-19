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
        <p className="small">These retailers show the same prices to everyone, so no account is needed. IKEA prices are checked automatically each time the app opens. B&Q and Wickes don't let programs read their websites, so check a product's price on their site and use "I checked this price" on it in the Shop. The price indicator at the bottom right shows how the checks are going.</p>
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
  const last = rows.reduce((m, r) => (r.checkedAt > m ? r.checkedAt : m), "");
  const depot = accounts.chosen || account;
  return (
    <>
      <div className="hw-status">
        <div><span className="small muted">Account</span><b>Not connected automatically</b></div>
        <div><span className="small muted">Depot used for quotes</span>
          {accounts.accounts.length > 1
            ? <select value={accounts.chosen} onChange={(e) => useFor(e.target.value)}>{accounts.accounts.map((a) => <option key={a} value={a}>{a || "Your account"}</option>)}</select>
            : <b>{depot || "Not set yet"}</b>}
        </div>
        <div><span className="small muted">Last prices brought in</span><b>{last ? new Date(last).toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" }) : "None yet"}</b>{rows.length > 0 && <span className="small muted">{rows.length} price{rows.length === 1 ? "" : "s"}</span>}</div>
      </div>
      <p className="small">Howdens doesn't offer a way for other apps to check trade prices, so the app can't check them by itself. Bring them in from a quote or price list from your Howdens account instead.</p>
      <div className="trade-form">
        <label>Depot or account name
          <input value={account} onChange={(e) => setAccount(e.target.value)} placeholder="e.g. Paisley depot" list="howdens-accounts" />
          <datalist id="howdens-accounts">{accounts.accounts.map((a) => <option key={a} value={a} />)}</datalist>
        </label>
        <div className="seg small">
          <span>Prices are</span>
          <label className="check"><input type="radio" checked={!incVat} onChange={() => setIncVat(false)} /> without VAT</label>
          <label className="check"><input type="radio" checked={incVat} onChange={() => setIncVat(true)} /> with VAT</label>
          {!incVat && <label className="check">VAT rate <input className="narrow-input" value={vat} onChange={(e) => setVat(e.target.value)} inputMode="decimal" />%</label>}
        </div>
      </div>
      <div className="btn-row">
        <button className="btn primary" onClick={fromFile}>Import a quote or price list…</button>
        <button className="btn" onClick={() => api.howdensOpenWindow().catch((e) => setErr(errorText(e)))}>{rows.length ? "Reopen my Howdens account" : "Open my Howdens account"}</button>
      </div>
      <p className="muted small">"Open my Howdens account" shows Howdens' own website so you can sign in and download a quote or price list (as CSV or Excel). You sign in on Howdens' page; this app never sees your password.</p>
      {msg && <p className="small ok-text">{msg}</p>}
      {err && <p className="small error">{err}</p>}

      <details className="small">
        <summary>Other ways: paste prices, or open Howdens in your own browser</summary>
        <p className="small">Copy product codes and prices (from Howdens' website or a quote) and paste them here. The app shows what it found before anything is kept.</p>
        <textarea className="paste-box" value={text} onChange={(e) => setText(e.target.value)}
          placeholder={"Paste here (Ctrl+V), e.g.\nRKC8272  Base cabinet 1000mm  98.00"} />
        {preview && (
          preview.rows.length === 0
            ? <p className="small error">No Howdens product codes (like RKC8272) were found in what was pasted.</p>
            : <table className="q-table">
                <thead><tr><th>Code</th><th>Product</th><th>Price</th><th>Kept now</th></tr></thead>
                <tbody>{preview.rows.map((r) => (
                  <tr key={r.code}>
                    <td className="mono">{r.code}</td>
                    <td>{r.name || <span className="muted">Not in the catalogue</span>}</td>
                    <td>{r.pricePence ? money(r.pricePence) : <span className="muted">No price found</span>}</td>
                    <td>{r.currentPence ? money(r.currentPence) : "—"}</td>
                  </tr>))}
                </tbody>
              </table>
        )}
        <div className="btn-row">
          <button className="btn primary sm" disabled={usable.length === 0} onClick={keepPasted}>{usable.length ? `Keep ${usable.length} price${usable.length === 1 ? "" : "s"}` : "Keep prices"}</button>
          <button className="btn sm" onClick={() => api.openUrl(HOWDENS).catch((e) => setErr(errorText(e)))}>Open Howdens in my web browser</button>
        </div>
      </details>
      {rows.length > 0 && (
        <details className="small">
          <summary>Your Howdens prices ({rows.length})</summary>
          <KeptPrices rows={rows} vat={pct()} onChanged={reload} onError={setErr} />
        </details>
      )}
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
      <div className="row-between"><span /><input className="search-small" value={q} onChange={(e) => setQ(e.target.value)} placeholder="Find a code or product" /></div>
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
