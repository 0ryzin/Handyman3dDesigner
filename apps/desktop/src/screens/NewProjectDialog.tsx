import { useEffect, useState } from "react";
import { api, Customer, errorText, Project, ROOM_TYPES, RoomType } from "../api";
import { Icon } from "../components/Icon";
import { Modal } from "../components/Modal";

export function NewProjectDialog({ onClose, onCreated, customerId }: {
  onClose: () => void; onCreated: (p: Project) => void; customerId?: number;
}) {
  const [customers, setCustomers] = useState<Customer[]>([]);
  const [mode, setMode] = useState<"existing" | "new">("existing");
  const [selected, setSelected] = useState<number | null>(customerId ?? null);
  const [newName, setNewName] = useState("");
  const [newPhone, setNewPhone] = useState("");
  const [name, setName] = useState("");
  const [roomType, setRoomType] = useState<RoomType | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    api.listCustomers().then((c) => {
      setCustomers(c);
      if (c.length === 0) setMode("new");
    }).catch((e) => setError(errorText(e)));
  }, []);

  async function create() {
    setError(null);
    if (!roomType) return setError("Please choose a room type.");
    setBusy(true);
    try {
      let cid = selected;
      if (mode === "new") {
        const c = await api.saveCustomer({ name: newName, phone: newPhone, email: "", address: "", notes: "" });
        cid = c.id;
      }
      if (cid == null) throw "Please choose a customer.";
      const label = ROOM_TYPES.find((r) => r.id === roomType)!.label;
      onCreated(await api.createProject(cid, name.trim() || label, roomType));
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Modal title="New project" onClose={onClose} wide>
      <div className="form">
        <section>
          <h3>Customer</h3>
          {customers.length > 0 && (
            <div className="seg">
              <button className={mode === "existing" ? "on" : ""} onClick={() => setMode("existing")}>Existing customer</button>
              <button className={mode === "new" ? "on" : ""} onClick={() => setMode("new")}>New customer</button>
            </div>
          )}
          {mode === "existing" ? (
            <select className="input" value={selected ?? ""} onChange={(e) => setSelected(Number(e.target.value) || null)}>
              <option value="">Choose a customer…</option>
              {customers.map((c) => <option key={c.id} value={c.id}>{c.name}</option>)}
            </select>
          ) : (
            <div className="row2">
              <label>Name<input className="input" value={newName} onChange={(e) => setNewName(e.target.value)} autoFocus /></label>
              <label>Phone (optional)<input className="input" value={newPhone} onChange={(e) => setNewPhone(e.target.value)} /></label>
            </div>
          )}
        </section>
        <section>
          <h3>Room type</h3>
          <div className="room-tiles">
            {ROOM_TYPES.map((r) => (
              <button key={r.id} className={`room-tile ${roomType === r.id ? "on" : ""}`} onClick={() => setRoomType(r.id)}>
                <div className={`room-badge room-${r.id}`}><Icon name={r.id} size={24} /></div>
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
          <button className="btn primary" disabled={busy} onClick={create}>Create project</button>
        </footer>
      </div>
    </Modal>
  );
}
