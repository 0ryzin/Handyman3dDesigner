import { useEffect, useState } from "react";
import { api, BusinessProfile, EMPTY_BUSINESS, errorText } from "../api";

/**
 * The business's own details for customer proposals: trading name, logo and contact details.
 * Nothing is filled in for you: proposals show exactly what is entered here.
 */
export function BusinessScreen() {
  const [p, setP] = useState<BusinessProfile>(EMPTY_BUSINESS);
  const [msg, setMsg] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => { api.businessGet().then(setP).catch((e) => setError(errorText(e))); }, []);
  const set = (k: keyof BusinessProfile) => (e: { target: { value: string } }) => setP({ ...p, [k]: e.target.value });
  function pickLogo(f: File | undefined) {
    if (!f) return;
    if (f.size > 2_000_000) { setError("That picture is too large: please use one under 2 MB."); return; }
    const r = new FileReader();
    r.onload = () => setP((x) => ({ ...x, logo: String(r.result) }));
    r.readAsDataURL(f);
  }
  async function save() {
    setError(null); setMsg(null);
    try { setP(await api.businessSave(p)); setMsg("Saved. Proposals will show these details."); } catch (e) { setError(errorText(e)); }
  }
  return (
    <div className="page narrow">
      <h1>Your business</h1>
      <p className="muted">These details go on the proposals and quotes you give customers. Only what you enter here is shown.</p>
      <div className="card form">
        <label>Trading name<input className="input" value={p.tradingName} onChange={set("tradingName")} /></label>
        <div className="row2">
          <label>Logo
            <input type="file" accept="image/png,image/jpeg" onChange={(e) => pickLogo(e.target.files?.[0])} />
          </label>
          {p.logo ? <div className="biz-logo"><img src={p.logo} alt="Your logo" /><button className="btn sm" onClick={() => setP({ ...p, logo: "" })}>Remove logo</button></div> : <span className="muted small">No logo yet.</span>}
        </div>
        <label>Contact name<input className="input" value={p.contactName} onChange={set("contactName")} /></label>
        <label>Address<textarea className="input" rows={3} value={p.address} onChange={set("address")} /></label>
        <div className="row2">
          <label>Telephone<input className="input" value={p.phone} onChange={set("phone")} /></label>
          <label>Email<input className="input" value={p.email} onChange={set("email")} /></label>
        </div>
        <label>Website<input className="input" value={p.website} onChange={set("website")} /></label>
        <label>Notes at the end of every proposal <span className="muted small">(for example how long a quote stays valid, payment terms)</span><textarea className="input" rows={3} value={p.notes} onChange={set("notes")} /></label>
        {error && <p className="problem">{error}</p>}
        {msg && <p className="ok small">{msg}</p>}
        <div><button className="btn primary" onClick={save}>Save</button></div>
      </div>
    </div>
  );
}
