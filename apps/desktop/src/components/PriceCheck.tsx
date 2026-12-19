import { useEffect, useState } from "react";
import { api, CheckRow, PriceStatus } from "../api";

const LABEL: Record<PriceStatus["status"], [string, string]> = {
  confirmed: ["Price confirmed", "ok"],
  outdated: ["Price may be out of date", "warn"],
  unconfirmed: ["Price not confirmed", "muted-badge"],
};

function day(iso: string) {
  if (!iso) return "";
  const d = new Date(iso.length <= 10 ? iso + "T12:00:00" : iso);
  return isNaN(d.getTime()) ? iso : d.toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" });
}

/** A small badge: how sure this product's price is. */
export function PriceBadge({ s }: { s: PriceStatus | undefined }) {
  if (!s) return null;
  const [text, cls] = LABEL[s.status] ?? LABEL.unconfirmed;
  const title = [s.checkedOn && `Checked ${day(s.checkedOn)}`, s.source, s.vat, s.tradeAccount && `Account: ${s.tradeAccount}`].filter(Boolean).join(" · ");
  return <span className={`badge ${cls}`} title={title}>{text}</span>;
}

/** The plain-words line under a price: when and where it was checked, and VAT. */
export function priceLine(s: PriceStatus | undefined, retailer: string) {
  if (!s) return "";
  const when = s.checkedOn ? `checked ${day(s.checkedOn)}` : "never checked";
  const vat = s.vat ? `, ${s.vat}` : "";
  const acct = s.tradeAccount ? ` (${s.tradeAccount})` : "";
  if (s.status === "unconfirmed") {
    return retailer === "Howdens"
      ? "No price yet: Howdens trade prices depend on your account. Open Howdens and copy your prices in under Settings › Retailer accounts."
      : `No confirmed price (${when}).`;
  }
  return `${s.status === "confirmed" ? "Confirmed" : "Last confirmed"}: ${s.source}${acct}, ${when}${vat}.${s.status === "outdated" ? " It may have changed since; check before quoting." : ""}`;
}

const WHAT: Record<CheckRow["status"], string> = {
  ok: "Same price", changed: "Price changed", unavailable: "Unavailable", missing: "Page gone", failed: "Couldn't check", manual: "Check by hand",
};

/** The last few checks of one product (Smart Check history). */
export function CheckHistory({ productKey, refresh }: { productKey: string; refresh?: number }) {
  const [rows, setRows] = useState<CheckRow[] | null>(null);
  useEffect(() => { api.smartcheckHistory(productKey).then(setRows).catch(() => setRows([])); }, [productKey, refresh]);
  if (!rows || !rows.length) return null;
  return (
    <details className="small">
      <summary>Price checks ({rows.length})</summary>
      <ul className="plain-list">
        {rows.slice(0, 8).map((r, i) => (
          <li key={i}>
            <b>{day(r.checkedAt)}</b> · {WHAT[r.status] ?? r.status}{r.pricePence ? ` · £${(r.pricePence / 100).toFixed(2)}` : ""} · <span className="muted">{r.message}</span>
          </li>
        ))}
      </ul>
    </details>
  );
}

/**
 * "I checked this price": for retailers whose pages programs can't read (B&Q, Wickes), the user
 * looks at the product on the retailer's website and types the price shown; it is recorded as a
 * check with today's date and the price before it.
 */
export function ManualCheck({ productKey, retailer, onDone }: { productKey: string; retailer: string; onDone: (e: import("../api").ShopEntry) => void }) {
  const [open, setOpen] = useState(false);
  const [value, setValue] = useState("");
  const [err, setErr] = useState<string | null>(null);
  if (retailer === "Howdens") return null;
  if (!open) return <button className="btn small" onClick={() => setOpen(true)}>I checked this price…</button>;
  return (
    <span className="inline-edit">
      <span className="small">Price on {retailer}'s website today: £</span>
      <input autoFocus value={value} onChange={(e) => setValue(e.target.value)} inputMode="decimal" placeholder="0.00"
        onKeyDown={(e) => { if (e.key === "Escape") setOpen(false); }} />
      <button className="btn small primary" onClick={async () => {
        try { onDone(await api.smartcheckManual(productKey, value)); setOpen(false); setValue(""); setErr(null); }
        catch (x) { setErr(String(x)); }
      }}>Save</button>
      <button className="btn small" onClick={() => setOpen(false)}>Cancel</button>
      {err && <span className="error">{err}</span>}
    </span>
  );
}
