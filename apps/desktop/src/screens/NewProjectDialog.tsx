import { useEffect, useState } from "react";
import { api, Customer, errorText, Project, ROOM_TYPES, RoomType } from "../api";
import { RoomPicture } from "../components/RoomPicture";
import { Icon } from "../components/Icon";
import { Modal } from "../components/Modal";
import { useToast } from "../components/Toast";

export function NewProjectDialog({ onClose, onCreated, customerId }: {
  onClose: () => void; onCreated: (p: Project) => void; customerId?: number;
}) {
  const toast = useToast();
  const [customers, setCustomers] = useState<Customer[]>([]);
  const [mode, setMode] = useState<"existing" | "new">(customerId ? "existing" : "existing");
  const [selected, setSelected] = useState<number | null>(customerId ?? null);
  const [cName, setCName] = useState("");
  const [cPhone, setCPhone] = useState("");
  const [cEmail, setCEmail] = useState("");
  const [cAddress, setCAddress] = useState("");
  const [name, setName] = useState("");
  const [roomType, setRoomType] = useState<RoomType | null>(null);
  const [asking, setAsking] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    api.listCustomers().then((c) => {
      setCustomers(c);
      if (c.length === 0) setMode("new");
    }).catch((e) => setError(errorText(e)));
  }, []);

  const projectName = () => name.trim() || ROOM_TYPES.find((r) => r.id === roomType)!.label;
  const contact = () => ({ name: cName, phone: cPhone, email: cEmail, address: cAddress });

  /** Validates the form, then either creates the project or asks about saving a new customer. */
  function submit() {
    setError(null);
    if (!roomType) return setError("Please choose a room type.");
    if (mode === "existing") {
      if (selected == null) return setError("Please choose a customer, or switch to “New customer or one-off job”.");
      void finish({ customerId: selected });
    } else {
      if (!cName.trim()) return setError("Please enter the customer's name.");
      setAsking(true);
    }
  }

  async function finish(who: { customerId: number } | { contact: ReturnType<typeof contact> }, savedName?: string) {
    setBusy(true);
    try {
      const project = await api.createProject(who, projectName(), roomType!);
      if (savedName) toast(`Saved ${savedName} as a customer`);
      onCreated(project);
    } catch (e) {
      setAsking(false);
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  }

  async function saveCustomerAndCreate() {
    setBusy(true);
    try {
      const c = await api.saveCustomer({ name: cName, phone: cPhone, email: cEmail, address: cAddress, notes: "" });
      await finish({ customerId: c.id }, c.name);
    } catch (e) {
      setAsking(false);
      setError(errorText(e));
      setBusy(false);
    }
  }

  if (asking) {
    return (
      <Modal title="Save this customer?" onClose={() => setAsking(false)}>
        <div className="form confirm">
          <div className="who">
            <div className="room-badge"><Icon name="customers" size={24} /></div>
            <div>
              <strong>{cName.trim()}</strong>
              <span className="muted small">{[cPhone, cEmail, cAddress].map((x) => x.trim()).filter(Boolean).join(" · ") || "No other details"}</span>
            </div>
          </div>
          <p>Would you like to save this customer for future projects?</p>
          <p className="muted small">If you don't save, the details stay with this project only and the customer won't appear in your customer list.</p>
          <footer className="modal-foot">
            <button className="btn" disabled={busy} onClick={() => void finish({ contact: contact() })}>Don't Save</button>
            <button className="btn primary" disabled={busy} onClick={() => void saveCustomerAndCreate()} autoFocus>Save Customer</button>
          </footer>
        </div>
      </Modal>
    );
  }

  return (
    <Modal title="New project" onClose={onClose} wide>
      <div className="form">
        <section>
          <h3>Customer</h3>
          <div className="seg">
            <button className={mode === "existing" ? "on" : ""} onClick={() => setMode("existing")} disabled={customers.length === 0}>Existing customer</button>
            <button className={mode === "new" ? "on" : ""} onClick={() => setMode("new")}>New customer or one-off job</button>
          </div>
          {mode === "existing" ? (
            <select className="input" value={selected ?? ""} onChange={(e) => setSelected(Number(e.target.value) || null)}>
              <option value="">Choose a customer…</option>
              {customers.map((c) => <option key={c.id} value={c.id}>{c.name}</option>)}
            </select>
          ) : (
            <>
              <div className="row2">
                <label>Name<input className="input" value={cName} onChange={(e) => setCName(e.target.value)} autoFocus /></label>
                <label>Phone (optional)<input className="input" value={cPhone} onChange={(e) => setCPhone(e.target.value)} /></label>
              </div>
              <div className="row2">
                <label>Email (optional)<input className="input" value={cEmail} onChange={(e) => setCEmail(e.target.value)} /></label>
                <label>Address (optional)<input className="input" value={cAddress} onChange={(e) => setCAddress(e.target.value)} /></label>
              </div>
              <p className="muted small">You'll be asked whether to keep this customer for future projects.</p>
            </>
          )}
        </section>
        <section>
          <h3>Room type</h3>
          <div className="room-tiles">
            {ROOM_TYPES.map((r) => (
              <button key={r.id} className={`room-tile ${roomType === r.id ? "on" : ""}`} onClick={() => setRoomType(r.id)}>
                <RoomPicture type={r.id} />
                <strong>{r.label}</strong>
                <span className="muted small">{r.hint}</span>
              </button>
            ))}
          </div>
        </section>
        <section>
          <h3>Project name</h3>
          <input className="input" placeholder={roomType ? `e.g. ${ROOM_TYPES.find((r) => r.id === roomType)!.label} refit` : "e.g. Kitchen refit"}
            value={name} onChange={(e) => setName(e.target.value)} />
        </section>
        {error && <p className="error">{error}</p>}
        <footer className="modal-foot">
          <button className="btn" onClick={onClose}>Cancel</button>
          <button className="btn primary" disabled={busy} onClick={submit}>Create project</button>
        </footer>
      </div>
    </Modal>
  );
}
