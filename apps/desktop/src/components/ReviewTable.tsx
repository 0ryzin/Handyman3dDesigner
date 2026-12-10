import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api, Candidate, CommitReport, errorText, FieldState, ProductInput, RoomId, RowIssue } from "../api";
import { useSuppliers, useTaxonomy } from "./hooks";
import { Icon } from "./Icon";

const PAGE = 50;

type Filter = "all" | "problems" | "ready" | "existing" | "variants";

function hasExisting(c: Candidate): boolean {
  return !!c.duplicate && c.duplicate.productId != null && c.duplicate.kind !== "variant";
}
function isReady(c: Candidate): boolean {
  return c.errors.length === 0;
}

/** A review table for products waiting to be added: edit anything, tick the rows you want, import them together. */
export function ReviewTable({ rows, setRows, onImported, onClose }: {
  rows: Candidate[];
  setRows: (f: (prev: Candidate[]) => Candidate[]) => void;
  onImported: (report: CommitReport) => void;
  onClose: () => void;
}) {
  const { suppliers } = useSuppliers();
  const rooms = useTaxonomy();
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [filter, setFilter] = useState<Filter>("all");
  const [page, setPage] = useState(0);
  const [open, setOpen] = useState<Set<number>>(new Set());
  const [mode, setMode] = useState<"skip" | "update">("skip");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [report, setReport] = useState<CommitReport | null>(null);
  const [bulkCategory, setBulkCategory] = useState("");
  const [bulkRoom, setBulkRoom] = useState("");
  const [bulkSupplier, setBulkSupplier] = useState("");
  const timer = useRef<number | null>(null);
  const seen = useRef<Set<number>>(new Set());

  // Newly arrived rows are ticked if they have no problems and are not already in the catalogue.
  useEffect(() => {
    const fresh = rows.filter((r) => !seen.current.has(r.key));
    if (fresh.length === 0) return;
    fresh.forEach((r) => seen.current.add(r.key));
    setSelected((s) => {
      const n = new Set(s);
      fresh.forEach((r) => { if (isReady(r) && !hasExisting(r)) n.add(r.key); });
      return n;
    });
  }, [rows]);

  // Re-check after edits, once typing pauses.
  const recheck = useCallback((all: Candidate[]) => {
    api.checkCandidates(all).then((checked) => {
      const by = new Map(checked.map((c) => [c.key, c]));
      setRows((prev) => prev.map((r) => { const c = by.get(r.key); return c ? { ...r, errors: c.errors, duplicate: c.duplicate } : r; }));
    }).catch((e) => setError(errorText(e)));
  }, [setRows]);
  const rowsRef = useRef(rows);
  rowsRef.current = rows;
  const schedule = useCallback(() => {
    if (timer.current) window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => recheck(rowsRef.current), 700);
  }, [recheck]);
  useEffect(() => { schedule(); return () => { if (timer.current) window.clearTimeout(timer.current); }; }, []); // eslint-disable-line react-hooks/exhaustive-deps

  const edit = (key: number, patch: Partial<ProductInput>, field?: string) => {
    setRows((prev) => prev.map((r) => r.key !== key ? r : {
      ...r,
      input: { ...r.input, ...patch },
      fieldStatus: field ? { ...r.fieldStatus, [field]: "found" as FieldState } : r.fieldStatus,
    }));
    schedule();
  };

  const counts = useMemo(() => ({
    total: rows.length,
    ready: rows.filter((r) => isReady(r) && !hasExisting(r)).length,
    problems: rows.filter((r) => !isReady(r)).length,
    existing: rows.filter(hasExisting).length,
    variants: rows.filter((r) => r.duplicate?.kind === "variant").length,
  }), [rows]);

  const shown = useMemo(() => rows.filter((r) => {
    switch (filter) {
      case "problems": return !isReady(r);
      case "ready": return isReady(r) && !hasExisting(r);
      case "existing": return hasExisting(r);
      case "variants": return r.duplicate?.kind === "variant";
      default: return true;
    }
  }), [rows, filter]);
  const pages = Math.max(1, Math.ceil(shown.length / PAGE));
  const pg = Math.min(page, pages - 1);
  const visible = shown.slice(pg * PAGE, pg * PAGE + PAGE);

  const toggle = (key: number) => setSelected((s) => { const n = new Set(s); if (n.has(key)) n.delete(key); else n.add(key); return n; });
  const selectedRows = rows.filter((r) => selected.has(r.key));
  const importable = selectedRows.filter(isReady);

  function applyToSelected(patch: Partial<ProductInput>, field: string) {
    setRows((prev) => prev.map((r) => selected.has(r.key) ? { ...r, input: { ...r.input, ...patch }, fieldStatus: { ...r.fieldStatus, [field]: "found" as FieldState } } : r));
    schedule();
  }

  async function doImport() {
    setBusy(true);
    setError(null);
    try {
      const sent = importable;
      const r = await api.commitCandidates(sent, mode);
      const failedPos = new Set(r.failed.map((f) => f.row));
      const kept = new Set<number>();
      sent.forEach((c, i) => {
        const pos = c.row ?? i + 1;
        const skipped = mode === "skip" && hasExisting(c) && c.duplicate?.kind === "same-code";
        if (failedPos.has(pos) || skipped) kept.add(c.key);
      });
      setRows((prev) => prev.filter((c) => !sent.some((s) => s.key === c.key) || kept.has(c.key)));
      setSelected((s) => { const n = new Set(s); sent.forEach((c) => n.delete(c.key)); return n; });
      setReport(r);
      onImported(r);
      schedule();
    } catch (e) { setError(errorText(e)); }
    finally { setBusy(false); }
  }

  async function saveProblems(issues: RowIssue[]) {
    try { await api.saveImportReport(issues); } catch (e) { setError(errorText(e)); }
  }

  const cls = (c: Candidate, f: string) => `cell ${c.fieldStatus[f] ?? ""}`;
  const text = (c: Candidate, f: keyof ProductInput, st: string, w?: number, ph?: string) => (
    <input className={cls(c, st)} style={w ? { width: w } : undefined} placeholder={ph} value={String(c.input[f] ?? "")}
      onChange={(e) => edit(c.key, { [f]: e.target.value } as Partial<ProductInput>, st)} />
  );
  const num = (c: Candidate, f: "widthMm" | "heightMm" | "depthMm", st: string) => (
    <input className={cls(c, st)} style={{ width: 62 }} inputMode="numeric" value={c.input[f] || ""} placeholder="mm"
      onChange={(e) => edit(c.key, { [f]: Math.max(0, Math.round(Number(e.target.value) || 0)) } as Partial<ProductInput>, st)} />
  );

  return (
    <div className="review">
      <div className="review-bar">
        <strong>{counts.total} {counts.total === 1 ? "product" : "products"}</strong>
        <span className="muted small">{counts.ready} ready · {counts.problems} need attention · {counts.existing} already in the catalogue · {counts.variants} possible variants</span>
        <span className="spacer" />
        <select className="input sm" value={filter} onChange={(e) => { setFilter(e.target.value as Filter); setPage(0); }} aria-label="Show">
          <option value="all">Show all</option>
          <option value="problems">Needs attention</option>
          <option value="ready">Ready to import</option>
          <option value="existing">Already in the catalogue</option>
          <option value="variants">Possible variants</option>
        </select>
      </div>
      <div className="review-bar tools">
        <button className="btn sm" onClick={() => setSelected(new Set(rows.filter((r) => isReady(r) && !hasExisting(r)).map((r) => r.key)))}>Tick all ready</button>
        <button className="btn sm" onClick={() => setSelected(new Set())}>Untick all</button>
        <span className="sep" />
        <select className="input sm" value={bulkSupplier} onChange={(e) => setBulkSupplier(e.target.value)} aria-label="Supplier for ticked rows">
          <option value="">Set supplier…</option>
          {suppliers.map((s) => <option key={s.name}>{s.name}</option>)}
        </select>
        <button className="btn sm" disabled={!bulkSupplier || selected.size === 0} onClick={() => { applyToSelected({ retailer: bulkSupplier }, "retailer"); setBulkSupplier(""); }}>Apply</button>
        <select className="input sm" value={bulkRoom} onChange={(e) => setBulkRoom(e.target.value)} aria-label="Room for ticked rows">
          <option value="">Set room…</option>
          {rooms.map((r) => <option key={r.id} value={r.id}>{r.label}</option>)}
        </select>
        <input className="input sm" list="review-cats" placeholder="Set category…" value={bulkCategory} onChange={(e) => setBulkCategory(e.target.value)} style={{ width: 160 }} />
        <button className="btn sm" disabled={(!bulkRoom && !bulkCategory) || selected.size === 0} onClick={() => {
          const patch: Partial<ProductInput> = {};
          if (bulkRoom) patch.roomTypes = [bulkRoom as RoomId];
          if (bulkCategory) patch.category = bulkCategory;
          applyToSelected(patch, bulkCategory ? "category" : "roomTypes");
          setBulkRoom(""); setBulkCategory("");
        }}>Apply</button>
        <button className="btn sm" disabled={selected.size === 0} title="Only tick this for rows you have checked against the retailer's page yourself"
          onClick={() => applyToSelected({ verification: "verified" }, "verification")}>Mark ticked as verified</button>
        <datalist id="review-cats">{Array.from(new Set(rooms.flatMap((r) => r.categories))).map((c) => <option key={c} value={c} />)}</datalist>
      </div>
      {error && <p className="error pad">{error}</p>}
      <div className="review-scroll">
        <table className="rtable">
          <thead>
            <tr>
              <th></th><th>Check</th><th>Supplier</th><th>Name</th><th>Code</th><th>Price £</th><th>W</th><th>H</th><th>D</th>
              <th>Colour</th><th>Material</th><th>Finish</th><th>Category</th><th>Room</th><th>Link</th><th>Verified</th>
            </tr>
          </thead>
          <tbody>
            {visible.map((c) => {
              const issues = c.errors.length + c.notes.length + (c.duplicate ? 1 : 0);
              const expanded = open.has(c.key) || c.errors.length > 0;
              return (
                <RowGroup key={c.key} expanded={expanded && issues > 0}
                  main={(
                    <tr className={`${isReady(c) ? "" : "bad"} ${hasExisting(c) ? "dup" : ""}`}>
                      <td><input type="checkbox" aria-label="Import this product" checked={selected.has(c.key)} onChange={() => toggle(c.key)} /></td>
                      <td>
                        <button className={`status ${c.errors.length ? "err" : c.duplicate ? "dupe" : c.notes.length ? "note" : "ok"}`}
                          onClick={() => setOpen((o) => { const n = new Set(o); if (n.has(c.key)) n.delete(c.key); else n.add(c.key); return n; })}
                          title="Show the details">
                          {c.errors.length ? "Fix" : c.duplicate ? (c.duplicate.kind === "variant" ? "Variant?" : "Exists") : c.notes.length ? "Check" : "OK"}
                        </button>
                      </td>
                      <td>
                        <select className={cls(c, "retailer")} value={c.input.retailer} onChange={(e) => edit(c.key, { retailer: e.target.value }, "retailer")}>
                          <option value="">Choose…</option>
                          {suppliers.map((s) => <option key={s.name}>{s.name}</option>)}
                          {c.input.retailer && !suppliers.some((s) => s.name === c.input.retailer) && <option>{c.input.retailer}</option>}
                        </select>
                      </td>
                      <td>{text(c, "name", "name", 240)}</td>
                      <td>{text(c, "code", "code", 110)}</td>
                      <td>{text(c, "price", "price", 80)}</td>
                      <td>{num(c, "widthMm", "width")}</td>
                      <td>{num(c, "heightMm", "height")}</td>
                      <td>{num(c, "depthMm", "depth")}</td>
                      <td>{text(c, "colour", "colour", 90)}</td>
                      <td>{text(c, "material", "material", 90)}</td>
                      <td>{text(c, "finish", "finish", 80)}</td>
                      <td><input className={cls(c, "category")} list="review-cats" style={{ width: 150 }} value={c.input.category} onChange={(e) => edit(c.key, { category: e.target.value }, "category")} /></td>
                      <td>
                        <select className={cls(c, "roomTypes")} value={c.input.roomTypes[0] ?? ""} onChange={(e) => edit(c.key, { roomTypes: e.target.value ? [e.target.value as RoomId] : [] }, "roomTypes")}>
                          <option value="">Any room</option>
                          {rooms.map((r) => <option key={r.id} value={r.id}>{r.label}</option>)}
                        </select>
                      </td>
                      <td>{text(c, "productUrl", "productUrl", 170, "https://…")}</td>
                      <td className="center"><input type="checkbox" aria-label="Checked against the retailer's page" checked={c.input.verification === "verified"}
                        onChange={(e) => edit(c.key, { verification: e.target.checked ? "verified" : "needs_checking" })} /></td>
                    </tr>
                  )}
                  detail={(
                    <tr className="detail"><td></td><td colSpan={15}>
                      {c.errors.map((e, i) => <p key={`e${i}`} className="error small">{e}</p>)}
                      {c.duplicate && <p className="small warn-text">{c.duplicate.message}</p>}
                      {c.notes.map((n, i) => <p key={`n${i}`} className="small muted">{n}</p>)}
                      {c.raw && <p className="small muted ellip">From: {c.raw}</p>}
                    </td></tr>
                  )} />
              );
            })}
            {visible.length === 0 && <tr><td colSpan={16} className="muted pad">Nothing to show here.</td></tr>}
          </tbody>
        </table>
      </div>
      <div className="review-bar foot">
        {pages > 1 && (
          <span className="pager">
            <button className="btn sm" disabled={pg === 0} onClick={() => setPage(pg - 1)}>‹ Previous</button>
            <span className="muted small">Rows {pg * PAGE + 1}–{Math.min(shown.length, pg * PAGE + PAGE)} of {shown.length}</span>
            <button className="btn sm" disabled={pg >= pages - 1} onClick={() => setPage(pg + 1)}>Next ›</button>
          </span>
        )}
        <span className="spacer" />
        <label className="check">If a product is already in the catalogue:
          <select className="input sm" value={mode} onChange={(e) => setMode(e.target.value as "skip" | "update")}>
            <option value="skip">leave it as it is</option>
            <option value="update">update it (empty cells keep stored details)</option>
          </select>
        </label>
        <button className="btn" onClick={onClose}>Close</button>
        <button className="btn primary" disabled={busy || importable.length === 0} onClick={doImport}>
          <Icon name="upload" size={16} /> Import {importable.length} {importable.length === 1 ? "product" : "products"}
        </button>
      </div>
      {selected.size > importable.length && <p className="small warn-text pad">{selected.size - importable.length} ticked {selected.size - importable.length === 1 ? "row has" : "rows have"} problems and will not be imported until fixed.</p>}
      {report && (
        <div className="import-summary pad">
          <p><strong>{report.created}</strong> added{report.updated > 0 && <>, <strong>{report.updated}</strong> updated</>}{report.skippedExisting > 0 && <>, <strong>{report.skippedExisting}</strong> already in the catalogue (left as they were)</>}.
            {" "}Everything added from pasted text starts as “Needs checking” until you confirm it.</p>
          {report.failed.length > 0 && (
            <div className="issues bad">
              <strong>{report.failed.length} could not be saved</strong>
              <ul>{report.failed.slice(0, 6).map((f, i) => <li key={i}>Row {f.row}: {f.message}</li>)}</ul>
              <button className="btn sm" onClick={() => saveProblems(report.failed)}>Save this list as a spreadsheet</button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}

function RowGroup({ main, detail, expanded }: { main: React.ReactNode; detail: React.ReactNode; expanded: boolean }) {
  return <>{main}{expanded && detail}</>;
}
