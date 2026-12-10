import { useState } from "react";
import { api, errorText, ImportOptions, ImportPreview, ImportReport, PickedFile, RETAILERS } from "../api";
import { Icon } from "./Icon";
import { Modal } from "./Modal";
import { useToast } from "./Toast";

/** Import products from a .csv or .xlsx file: choose file, check the column matching, see a dry run, then import. */
export function ImportDialog({ onClose, onImported }: { onClose: () => void; onImported: () => void }) {
  const [file, setFile] = useState<PickedFile | null>(null);
  const [preview, setPreview] = useState<ImportPreview | null>(null);
  const [mapping, setMapping] = useState<Record<string, number | null>>({});
  const [retailer, setRetailer] = useState("");
  const [unit, setUnit] = useState<"mm" | "cm" | "m">("mm");
  const [update, setUpdate] = useState(false);
  const [check, setCheck] = useState<ImportReport | null>(null);
  const [done, setDone] = useState<ImportReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const toast = useToast();

  const options = (): ImportOptions => ({ mapping, defaultRetailer: retailer, unit, updateExisting: update });

  async function choose() {
    try {
      const f = await api.pickImportFile();
      if (!f) return;
      const pv = await api.importPreview(f.path);
      setFile(f); setPreview(pv); setMapping(pv.mapping); setCheck(null); setDone(null); setError(null);
    } catch (e) { setError(errorText(e)); }
  }
  async function template() {
    try { const p = await api.saveImportTemplate(); if (p) toast("Template saved. Fill it in, then import it here."); }
    catch (e) { setError(errorText(e)); }
  }
  async function run(dry: boolean) {
    if (!file) return;
    setBusy(true);
    try {
      const r = await api.importRun(file.path, options(), dry);
      setError(null);
      if (dry) setCheck(r); else { setDone(r); onImported(); }
    } catch (e) { setError(errorText(e)); }
    finally { setBusy(false); }
  }
  async function saveProblems(r: ImportReport) {
    try { const p = await api.saveImportReport(r); if (p) toast("Problem list saved"); } catch (e) { setError(errorText(e)); }
  }
  const change = (k: string, v: string) => { setMapping((m) => ({ ...m, [k]: v === "" ? null : Number(v) })); setCheck(null); };

  const summary = (r: ImportReport, past: boolean) => (
    <div className="import-summary">
      <p><strong>{r.created}</strong> {past ? "added" : "will be added"}
        {r.updated > 0 && <>, <strong>{r.updated}</strong> {past ? "updated" : "will be updated"}</>}
        {r.skippedExisting > 0 && <>, <strong>{r.skippedExisting}</strong> already in the catalogue (left unchanged)</>}
        {r.photosAdded > 0 && <>, <strong>{r.photosAdded}</strong> {r.photosAdded === 1 ? "photo" : "photos"}</>}.
      </p>
      {r.errors.length > 0 && (
        <div className="issues bad">
          <strong>{r.errors.length} {r.errors.length === 1 ? "row" : "rows"} can't be imported</strong>
          <ul>{r.errors.slice(0, 8).map((e, i) => <li key={i}>Row {e.row}: {e.message}</li>)}</ul>
          {r.errors.length > 8 && <p className="small">…and {r.errors.length - 8} more.</p>}
        </div>
      )}
      {r.warnings.length > 0 && (
        <div className="issues warn">
          <strong>{r.warnings.length} {r.warnings.length === 1 ? "problem" : "problems"} with photos</strong> (the products are still imported)
          <ul>{r.warnings.slice(0, 5).map((e, i) => <li key={i}>Row {e.row}: {e.message}</li>)}</ul>
        </div>
      )}
      {(r.errors.length > 0 || r.warnings.length > 0) && (
        <button className="btn sm" onClick={() => saveProblems(r)}>Save the problem list as a spreadsheet</button>
      )}
    </div>
  );

  return (
    <Modal title="Import products from a spreadsheet" onClose={onClose} wide>
      <div className="form import">
        {done ? (
          <>
            <h3>Import finished</h3>
            {summary(done, true)}
            <footer className="modal-foot"><button className="btn primary" onClick={onClose}>Done</button></footer>
          </>
        ) : !preview || !file ? (
          <>
            <p>Choose a <strong>.csv</strong> or <strong>.xlsx</strong> spreadsheet with one product per row. Prices, sizes, codes and links must be ones you have checked yourself; the app never looks anything up on the web.</p>
            <ul className="steps">
              <li>Photos: put the picture files in the same folder as the spreadsheet and write each file name in the photo column.</li>
              <li>Prices are in pounds. Sizes can be like 600, 60cm or 0.6m.</li>
              <li>Products already in the catalogue (same retailer and code) are left alone unless you choose to update them.</li>
            </ul>
            {error && <p className="error">{error}</p>}
            <footer className="modal-foot">
              <button className="btn" onClick={template}>Get a blank template</button>
              <span className="spacer" />
              <button className="btn" onClick={onClose}>Cancel</button>
              <button className="btn primary" onClick={choose}><Icon name="upload" size={16} /> Choose spreadsheet…</button>
            </footer>
          </>
        ) : (
          <>
            <p><strong>{file.name}</strong> · {preview.rowCount} {preview.rowCount === 1 ? "product" : "products"} found. <button className="link" onClick={choose}>Choose a different file</button></p>
            <div className="grid2">
              <label>Retailer for rows that don't say
                <select className="input" value={retailer} onChange={(e) => { setRetailer(e.target.value); setCheck(null); }}>
                  <option value="">{mapping.retailer != null ? "(use the file's retailer column)" : "Choose…"}</option>
                  {RETAILERS.map((r) => <option key={r}>{r}</option>)}
                </select>
              </label>
              <label>Sizes without a unit are in
                <select className="input" value={unit} onChange={(e) => { setUnit(e.target.value as "mm" | "cm" | "m"); setCheck(null); }}>
                  <option value="mm">millimetres</option><option value="cm">centimetres</option><option value="m">metres</option>
                </select>
              </label>
            </div>
            <div className="map-table">
              <div className="map-head"><span>Information</span><span>Column in your file</span><span>First row</span></div>
              {preview.fields.map((f) => (
                <div key={f.key} className="map-row">
                  <span>{f.label}{f.required && <em> *</em>}</span>
                  <select className="input sm" value={mapping[f.key] ?? ""} onChange={(e) => change(f.key, e.target.value)}>
                    <option value="">(not in my file)</option>
                    {preview.headers.map((h, i) => <option key={i} value={i}>{h || `Column ${i + 1}`}</option>)}
                  </select>
                  <span className="muted small ellip">{mapping[f.key] != null ? preview.sampleRows[0]?.[mapping[f.key] as number] ?? "" : ""}</span>
                </div>
              ))}
            </div>
            <label className="check"><input type="checkbox" checked={update} onChange={(e) => { setUpdate(e.target.checked); setCheck(null); }} />
              Update products that are already in the catalogue (empty cells keep what is stored)</label>
            {check && (<><h3>Check result (nothing has been imported yet)</h3>{summary(check, false)}</>)}
            {error && <p className="error">{error}</p>}
            <footer className="modal-foot">
              <button className="btn" onClick={onClose}>Cancel</button>
              <button className="btn" disabled={busy} onClick={() => run(true)}>Check the file</button>
              <button className="btn primary" disabled={busy || !check || check.created + check.updated === 0} onClick={() => run(false)}
                title={check ? "" : "Check the file first"}>
                Import {check ? check.created + check.updated : ""} {check && check.created + check.updated === 1 ? "product" : "products"}
              </button>
            </footer>
          </>
        )}
      </div>
    </Modal>
  );
}
