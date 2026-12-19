import { useState } from "react";
import { api, Candidate, CommitReport, errorText, Extracted, ImportOptions, ImportPreview, PickedFile } from "../api";
import { useSuppliers } from "./hooks";
import { Icon } from "./Icon";
import { Modal } from "./Modal";
import { ReviewTable } from "./ReviewTable";
import { useToast } from "./Toast";

type Tab = "links" | "text" | "file";

/** Bulk entry: paste links, paste page text, or load a spreadsheet. Everything lands in one review table. */
export function AddProductsDialog({ defaultSupplier, onClose, onImported }: {
  defaultSupplier?: string; onClose: () => void; onImported: () => void;
}) {
  const { suppliers } = useSuppliers();
  const toast = useToast();
  const [tab, setTab] = useState<Tab>("links");
  const [hint, setHint] = useState(defaultSupplier ?? "");
  const [links, setLinks] = useState("");
  const [pages, setPages] = useState("");
  const [file, setFile] = useState<PickedFile | null>(null);
  const [preview, setPreview] = useState<ImportPreview | null>(null);
  const [mapping, setMapping] = useState<Record<string, number | null>>({});
  const [unit, setUnit] = useState<"mm" | "cm" | "m">("mm");
  const [rows, setRows] = useState<Candidate[] | null>(null);
  const [ignored, setIgnored] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [imported, setImported] = useState(false);

  function receive(x: Extracted) {
    // keys from different batches must not clash
    setRows((prev) => {
      const base = (prev ?? []).reduce((m, c) => Math.max(m, c.key), 0);
      return [...(prev ?? []), ...x.candidates.map((c, i) => ({ ...c, key: base + i + 1 }))];
    });
    setIgnored(x.ignored);
    setError(null);
  }
  async function run(fn: () => Promise<Extracted>) {
    setBusy(true);
    try { const x = await fn(); if (x.candidates.length === 0) setError("Nothing was found to add. " + (x.ignored[0] ?? "")); else receive(x); }
    catch (e) { setError(errorText(e)); }
    finally { setBusy(false); }
  }
  async function chooseFile() {
    try {
      const f = await api.pickImportFile();
      if (!f) return;
      const pv = await api.importPreview(f.path);
      setFile(f); setPreview(pv); setMapping(pv.mapping); setError(null);
    } catch (e) { setError(errorText(e)); }
  }
  async function template(format: "csv" | "xlsx") {
    try { const p = await api.saveMasterTemplate(format); if (p) toast("Template saved. Fill it in, then load it here."); }
    catch (e) { setError(errorText(e)); }
  }
  const fileOptions = (): ImportOptions => ({ mapping, defaultRetailer: hint, unit });

  function onDone(r: CommitReport) {
    setImported(true);
    onImported();
    toast(`${r.created} added${r.updated ? `, ${r.updated} updated` : ""}`);
  }
  function close() {
    if (rows && rows.length > 0 && !imported && !window.confirm("There are products here that have not been imported. Close anyway?")) return;
    onClose();
  }

  if (rows) {
    return (
      <Modal title="Check the products before they are added" onClose={close} huge>
        <ReviewTable rows={rows} setRows={(f) => setRows((p) => f(p ?? []))} onImported={onDone} onClose={close} />
        <div className="review-bar">
          <button className="btn sm" onClick={() => setRows(null)}>＋ Add more from links, text or a file</button>
          {ignored.length > 0 && <span className="muted small ellip">Not used: {ignored.slice(0, 2).join("; ")}{ignored.length > 2 ? ` …and ${ignored.length - 2} more` : ""}</span>}
        </div>
      </Modal>
    );
  }

  const supplierSelect = (
    <label>Supplier <span className="muted small">(optional — taken from the link when possible)</span>
      <select className="input" value={hint} onChange={(e) => setHint(e.target.value)}>
        <option value="">Work it out from the link or text</option>
        {suppliers.map((s) => <option key={s.name}>{s.name}</option>)}
      </select>
    </label>
  );

  return (
    <Modal title="Add products" onClose={onClose} wide>
      <div className="form import">
        <div className="retailer-tabs" role="tablist">
          <button role="tab" className={tab === "links" ? "on" : ""} onClick={() => setTab("links")}>Paste links</button>
          <button role="tab" className={tab === "text" ? "on" : ""} onClick={() => setTab("text")}>Paste page text</button>
          <button role="tab" className={tab === "file" ? "on" : ""} onClick={() => setTab("file")}>Spreadsheet</button>
        </div>
        {tab === "links" && (
          <>
            <p>Paste product page links, one per line. This keeps the link so you can open the page and order from it. <strong>The app does not visit the pages</strong>, so prices and sizes are not filled in from the link. Paste the page text on the next tab, or type them into the review table.</p>
            {supplierSelect}
            <textarea className="input" rows={8} placeholder="https://…" value={links} onChange={(e) => setLinks(e.target.value)} />
            <footer className="modal-foot">
              <button className="btn" onClick={onClose}>Cancel</button>
              <button className="btn primary" disabled={busy || !links.trim()} onClick={() => run(() => api.extractUrls(links, hint))}>Add to review table</button>
            </footer>
          </>
        )}
        {tab === "text" && (
          <>
            <p>Open a product page in your web browser, select all (Ctrl+A), copy (Ctrl+C) and paste it here. For several products, paste them one after another with a line of <code>---</code> between them. The app picks out the name, code, price, sizes and so on. Anything it is unsure about is marked, and nothing is invented.</p>
            {supplierSelect}
            <textarea className="input" rows={10} placeholder="Paste the page text here…" value={pages} onChange={(e) => setPages(e.target.value)} />
            <footer className="modal-foot">
              <button className="btn" onClick={onClose}>Cancel</button>
              <button className="btn primary" disabled={busy || !pages.trim()} onClick={() => run(() => api.extractPages(pages, hint))}>Read the text</button>
            </footer>
          </>
        )}
        {tab === "file" && (
          <>
            {!file || !preview ? (
              <>
                <p>Load a <strong>.csv</strong> or <strong>.xlsx</strong> with one product per row, as large as you like. Rows go into the same review table as pasted text. Use the master template so the columns match. It has instructions and one clearly marked example row, which is ignored on import.</p>
                <div className="cat-actions">
                  <button className="btn sm" onClick={() => template("xlsx")}>Get the Excel template</button>
                  <button className="btn sm" onClick={() => template("csv")}>Get the CSV template</button>
                </div>
                {error && <p className="error">{error}</p>}
                <footer className="modal-foot">
                  <button className="btn" onClick={onClose}>Cancel</button>
                  <button className="btn primary" onClick={chooseFile}><Icon name="upload" size={16} /> Choose file…</button>
                </footer>
              </>
            ) : (
              <>
                <p><strong>{file.name}</strong> · {preview.rowCount} {preview.rowCount === 1 ? "row" : "rows"}. <button className="link" onClick={chooseFile}>Choose a different file</button></p>
                <div className="grid2">
                  {supplierSelect}
                  <label>Sizes without a unit are in
                    <select className="input" value={unit} onChange={(e) => setUnit(e.target.value as "mm" | "cm" | "m")}>
                      <option value="mm">millimetres</option><option value="cm">centimetres</option><option value="m">metres</option>
                    </select>
                  </label>
                </div>
                <div className="map-table">
                  <div className="map-head"><span>Information</span><span>Column in your file</span><span>First row</span></div>
                  {preview.fields.map((f) => (
                    <div key={f.key} className="map-row">
                      <span>{f.label}{f.required && <em> *</em>}</span>
                      <select className="input sm" value={mapping[f.key] ?? ""} onChange={(e) => setMapping((m) => ({ ...m, [f.key]: e.target.value === "" ? null : Number(e.target.value) }))}>
                        <option value="">(not in my file)</option>
                        {preview.headers.map((h, i) => <option key={i} value={i}>{h || `Column ${i + 1}`}</option>)}
                      </select>
                      <span className="muted small ellip">{mapping[f.key] != null ? preview.sampleRows[0]?.[mapping[f.key] as number] ?? "" : ""}</span>
                    </div>
                  ))}
                </div>
                {error && <p className="error">{error}</p>}
                <footer className="modal-foot">
                  <button className="btn" onClick={onClose}>Cancel</button>
                  <button className="btn primary" disabled={busy} onClick={() => run(() => api.importCandidates(file.path, fileOptions()))}>Add to review table</button>
                </footer>
              </>
            )}
          </>
        )}
        {tab !== "file" && error && <p className="error">{error}</p>}
      </div>
    </Modal>
  );
}
