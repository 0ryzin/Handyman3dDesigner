import { useEffect, useState } from "react";
import { api, AppInfo, OverdueProduct, RetailerChecks, TradeImportReport } from "../api";
import { Logo } from "../components/Logo";
import { openTour } from "../components/Tutorial";
import { SMOOTHNESS_KEY, smoothnessOn } from "../design/Smoothness";

function SmoothnessToggle() {
  const [on, setOn] = useState(smoothnessOn());
  return (
    <label className="check">
      <input type="checkbox" checked={on} onChange={(e) => { setOn(e.target.checked); try { localStorage.setItem(SMOOTHNESS_KEY, e.target.checked ? "1" : "0"); } catch { /* not kept */ } }} />
      Show how smoothly the 3D view runs (a small readout in its corner)
    </label>
  );
}

/** Smart Check: how current each retailer's prices are, and which products are overdue. */
function ProductChecks() {
  const [rows, setRows] = useState<RetailerChecks[] | null>(null);
  const [last, setLast] = useState("");
  const [open, setOpen] = useState<string | null>(null);
  const [overdue, setOverdue] = useState<OverdueProduct[]>([]);
  useEffect(() => {
    api.smartcheckStatus().then(setRows).catch(() => setRows([]));
    api.smartcheckLastRun().then(setLast).catch(() => setLast(""));
  }, []);
  useEffect(() => { if (open) api.smartcheckOverdue(open).then(setOverdue).catch(() => setOverdue([])); }, [open]);
  if (!rows) return <p className="muted small">Counting…</p>;
  if (!rows.length) return <p className="muted small">Not available.</p>;
  return (
    <>
      <table className="q-table">
        <thead><tr><th>Retailer</th><th>Products</th><th>With a price</th><th>Checked recently</th><th>Due a check</th><th>Last checked</th><th>How</th></tr></thead>
        <tbody>
          {rows.map((r) => (
            <tr key={r.retailer}>
              <td>{r.retailer}</td><td>{r.products}</td><td>{r.priced}</td>
              <td>{r.current} <span className="muted small">(every {r.refreshDays} days)</span></td>
              <td>{r.due ? <button className="linklike" onClick={() => setOpen(open === r.retailer ? null : r.retailer)}>{r.due} — show</button> : 0}</td>
              <td>{r.newestCheck || "—"}</td>
              <td className="small">{r.retailer === "Howdens" ? "From your quote or price list" : r.automatic ? "Automatically" : "When opened in the Shop"}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {open && (
        <div className="card inset">
          <h4>{open}: due a check ({overdue.length}), oldest first</h4>
          {open === "Howdens"
            ? <p className="small">Howdens prices depend on your trade account, so the app never reads them from Howdens' website. Bring them in below from your own quote or price list.</p>
            : overdue[0] && !overdue[0].automatic
              ? <p className="small">{open} doesn't let programs read its pages, so these are checked when you open them in the Shop window: the price on the page is recorded with today's date.</p>
              : <p className="small">These are checked in the background, a few at a time, after the app starts.</p>}
          <ul className="plain-list small">
            {overdue.slice(0, 50).map((o) => <li key={o.key}>{o.name} <span className="muted">· {o.code} · last checked {o.lastChecked || "never"}</span></li>)}
          </ul>
          {overdue.length > 50 && <p className="muted small">…and {overdue.length - 50} more.</p>}
        </div>
      )}
      <p className="muted small">Smart Check keeps prices current without slowing the app. IKEA products are re-checked in the background after start-up, overdue ones first, one page every few seconds and at most 40 a session; it stops if IKEA refuses. B&Q and Wickes don't let programs read their pages, so their prices are checked when you open a product in the Shop window. A check that fails never replaces a price, and every check is kept with its date, so a price that has changed shows what it was before. Prices are as the retailers show them; check before quoting.</p>
      {last && <p className="muted small">Last background check: {last.replace("T", " ").replace("Z", " UTC")}</p>}
    </>
  );
}

/** Howdens trade prices, from the user's own quote or price list (never by signing in for them). */
function TradePrices() {
  const [account, setAccount] = useState(() => { try { return localStorage.getItem("h3d.howdens.account") ?? ""; } catch { return ""; } });
  const [incVat, setIncVat] = useState(false);
  const [vat, setVat] = useState("20");
  const [text, setText] = useState("");
  const [msg, setMsg] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);
  function keep() { try { localStorage.setItem("h3d.howdens.account", account); } catch { /* not kept */ } }
  function report(r: TradeImportReport) {
    keep();
    setErr(null);
    setMsg(`${r.matched.length} price${r.matched.length === 1 ? "" : "s"} brought in.`
      + (r.unknown.length ? ` ${r.unknown.length} code${r.unknown.length === 1 ? " isn't" : "s aren't"} in the catalogue (${r.unknown.slice(0, 6).join(", ")}${r.unknown.length > 6 ? "…" : ""}).` : "")
      + (r.noPrice.length ? ` ${r.noPrice.length} had no price that could be read.` : ""));
  }
  const pct = () => { const v = parseFloat(vat); return isFinite(v) && v >= 0 ? v : 0; };
  async function fromFile() {
    try { const f = await api.pickImportFile(); if (!f) return; report(await api.tradeImportFile(f.path, account, incVat, pct())); }
    catch (e) { setErr(String(e)); setMsg(null); }
  }
  async function fromText() {
    try { report(await api.tradeImportText(text, account, incVat, pct())); setText(""); }
    catch (e) { setErr(String(e)); setMsg(null); }
  }
  return (
    <>
      <p className="small">Howdens shows trade prices only to signed-in trade customers, and its terms ask for login details to be kept private and its website not to be copied. So this app never asks for your Howdens password or reads Howdens' website. Instead, bring in your own prices: a quote or price list saved from your Howdens account or given by your depot (CSV or Excel), or copy its lines and paste them here. Each price is kept with your account or depot name, whether it includes VAT, and today's date.</p>
      <div className="trade-form">
        <label>Account or depot<input value={account} onChange={(e) => setAccount(e.target.value)} placeholder="e.g. Paisley depot" /></label>
        <label className="check"><input type="checkbox" checked={incVat} onChange={(e) => setIncVat(e.target.checked)} /> Prices include VAT</label>
        {!incVat && <label>VAT rate to add for the basket (%)<input value={vat} onChange={(e) => setVat(e.target.value)} inputMode="decimal" /></label>}
        <textarea value={text} onChange={(e) => setText(e.target.value)} placeholder={"Paste lines from your quote, e.g.\nRKC8272  Base cabinet 1000mm  2  98.00"} />
      </div>
      <div className="btn-row">
        <button className="btn" onClick={fromFile}>Choose a CSV or Excel file…</button>
        <button className="btn primary" disabled={!text.trim()} onClick={fromText}>Bring in pasted prices</button>
      </div>
      {msg && <p className="small ok-text">{msg}</p>}
      {err && <p className="small error">{err}</p>}
    </>
  );
}

export function AboutScreen({ info }: { info: AppInfo }) {
  const engine = "Ok" in info.engine ? info.engine.Ok : null;
  const engineErr = "Err" in info.engine ? info.engine.Err : null;
  return (
    <div className="page narrow">
      <div className="about-head">
        <Logo size={64} />
        <div>
          <h1>{info.name}</h1>
          <p className="muted">Version {info.version} · {info.buildLabel}</p>
        </div>
      </div>
      <div className="card">
        <h3>This build</h3>
        <p>This is a development build, not the first release. It has customers and projects (saved on this computer), room design in 2D and 3D with real retailer products, a basket and quote for each project, customer proposals and final renders. Products are drawn from each retailer's stated details; where something isn't stated the product's note says so.</p>
      </div>
      <div className="card">
        <h3>Measurement engine check</h3>
        {engine ? (
          <p>Working. A {engine.widthMm / 1000} × {engine.depthMm / 1000} m test room solved with {engine.walls} walls, floor area {engine.floorAreaM2.toFixed(2)} m², volume {engine.volumeM3.toFixed(2)} m³.</p>
        ) : (
          <p className="error">Engine check failed: {engineErr}</p>
        )}
      </div>
      <div className="card">
        <h3>Smart Check: how current the prices are</h3>
        <ProductChecks />
      </div>
      <div className="card">
        <h3>Prices from your accounts (Howdens)</h3>
        <TradePrices />
      </div>
      <div className="card">
        <h3>Getting started</h3>
        <p className="small">A short tour in ten steps: starting a project, measuring the room, plan and 3D, finding and placing products, finishes, Smart Cut, Smart Fit and Smart Paint, editing a wall, final renders and the customer proposal.</p>
        <div><button className="btn primary" onClick={openTour}>Show the tour</button></div>
      </div>
      <div className="card">
        <h3>Checking smoothness on this computer</h3>
        <p className="small">Turn this on, open a room in 3D and turn the view. The corner shows how long each picture takes while the view moves (under 17 ms is about 60 pictures a second, under 33 ms about 30), how much is drawn and how long the room took to build. Try it with Standard and High quality.</p>
        <SmoothnessToggle />
      </div>
      <div className="card">
        <h3>Your data</h3>
        <p className="mono small">{info.dataPath}</p>
        <p className="muted small">Projects and customers are stored on this computer only. Uninstalling keeps them unless you choose to delete app data during uninstall.</p>
      </div>
    </div>
  );
}
