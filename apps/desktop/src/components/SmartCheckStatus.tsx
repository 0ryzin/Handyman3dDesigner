import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api, errorText, RunStatus, SmartChange, SmartSupport } from "../api";
import { Modal } from "./Modal";

const money = (p: number | null) => (p == null ? "—" : `£${(p / 100).toFixed(2)}`);
const when = (iso: string) => {
  const d = new Date(iso);
  return isNaN(d.getTime()) ? iso : d.toLocaleString("en-GB", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
};

/**
 * Smart Check's small status indicator: price checks run by themselves after the app opens; this
 * shows how they're going and opens the list of price changes and products needing attention.
 */
export function SmartCheckStatus() {
  const [s, setS] = useState<RunStatus | null>(null);
  const [open, setOpen] = useState(false);
  useEffect(() => {
    let alive = true;
    const load = () => api.smartcheckRunStatus().then((x) => alive && setS(x)).catch(() => undefined);
    void load();
    const t = setInterval(load, 20000);
    let un: (() => void) | undefined;
    listen<RunStatus>("smartcheck", () => void load()).then((u) => { un = u; }).catch(() => undefined);
    return () => { alive = false; clearInterval(t); un?.(); };
  }, []);
  if (!s) return null;
  const tone = s.state === "offline" || s.state === "refused" ? "warn" : s.changes > 0 || s.attention > 0 ? "note" : s.state === "checking" ? "busy" : "ok";
  return (
    <>
      <button className={`sc-pill ${tone}`} onClick={() => setOpen(true)} title="Smart Check: prices">
        <span className="sc-dot" />{s.message || "Smart Check"}
      </button>
      {open && <SmartCheckReview status={s} onStatus={setS} onClose={() => setOpen(false)} />}
    </>
  );
}

function SmartCheckReview({ status, onStatus, onClose }: { status: RunStatus; onStatus: (s: RunStatus) => void; onClose: () => void }) {
  const [list, setList] = useState<SmartChange[] | null>(null);
  const [support, setSupport] = useState<SmartSupport[]>([]);
  const [err, setErr] = useState<string | null>(null);
  const load = () => api.smartcheckChanges().then(setList).catch((e) => setErr(errorText(e)));
  useEffect(() => { void load(); api.smartcheckSupport().then(setSupport).catch(() => undefined); }, []);
  async function reviewed(key: string) {
    try { onStatus(await api.smartcheckMarkReviewed(key)); await load(); } catch (e) { setErr(errorText(e)); }
  }
  return (
    <Modal title="Smart Check: prices" onClose={onClose} wide>
      <div className="form sc-review">
      <p className="small">{status.message}{status.finishedAt ? ` · last run ${when(status.finishedAt)}` : ""}</p>
      {list && list.length === 0 && <p className="muted small">No price changes or products needing attention to review.</p>}
      {list && list.length > 0 && (
        <table className="q-table small">
          <thead><tr><th>Product</th><th>Retailer</th><th className="num">Was</th><th className="num">Now</th><th>Checked</th><th>Status</th><th /></tr></thead>
          <tbody>{list.map((c) => (
            <tr key={c.productKey}>
              <td>{c.name}<div className="muted">{c.code}{c.account ? ` · ${c.account}` : ""}{c.vat ? ` · ${c.vat}` : ""}</div></td>
              <td>{c.retailer}</td>
              <td className="num">{money(c.previousPence)}</td>
              <td className="num">{c.status === "changed" ? money(c.newPence) : "—"}</td>
              <td className="nowrap">{when(c.checkedAt)}</td>
              <td>{c.status === "changed" ? <span className="badge ok">Price confirmed</span> : <span className="badge warn">{c.status === "missing" ? "Page gone: check it" : "Unavailable: check it"}</span>}</td>
              <td><button className="btn sm" onClick={() => reviewed(c.productKey)}>Reviewed</button></td>
            </tr>))}
          </tbody>
        </table>
      )}
      <div className="btn-row">
        {list && list.length > 1 && <button className="btn sm" onClick={() => reviewed("")}>Mark all as reviewed</button>}
        <button className="btn sm" disabled={status.state === "checking"} onClick={() => api.smartcheckCheckNow().then(() => setTimeout(() => api.smartcheckRunStatus().then(onStatus), 500))}>Check again now</button>
      </div>
      <h4>Which prices are checked automatically</h4>
      <ul className="plain-list small">{support.map((x) => <li key={x.retailer}><b>{x.retailer}:</b> {x.automatic ? "automatic. " : "not automatic. "}{x.how}</li>)}</ul>
      <p className="muted small">A check that fails never replaces a price. Changed prices replace the old one in the catalogue; baskets keep the price they were saved with and show that it has changed.</p>
      {err && <p className="error small">{err}</p>}
      </div>
    </Modal>
  );
}
