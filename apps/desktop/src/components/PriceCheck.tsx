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
      ? "No price yet: Howdens trade prices depend on your account. Bring them in from your own quote or price list (About › Prices from your accounts), or type one in."
      : `No confirmed price (${when}).`;
  }
  return `${s.status === "confirmed" ? "Confirmed" : "Last confirmed"}: ${s.source}${acct}, ${when}${vat}.${s.status === "outdated" ? " It may have changed since; check before quoting." : ""}`;
}

const WHAT: Record<CheckRow["status"], string> = {
  ok: "Same price", changed: "Price changed", unavailable: "Unavailable", failed: "Couldn't check", manual: "Check by hand",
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
