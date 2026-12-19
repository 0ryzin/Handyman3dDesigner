import { useState } from "react";
import { api, Customer, errorText, Project, roomLabel } from "../api";
import { Modal } from "../components/Modal";
import { useToast } from "../components/Toast";

/**
 * Shown instead of a plain delete when a customer still has projects. Nothing is
 * deleted automatically: each project is moved, kept as a one-off job, or deleted
 * only after an explicit second click.
 */
export function CustomerInUseDialog({ customer, projects, others, onChanged, onClose, onDeleted }: {
  customer: { id: number; name: string };
  projects: Project[];
  others: Customer[];
  onChanged: () => void;
  onClose: () => void;
  onDeleted: () => void;
}) {
  const toast = useToast();
  const [confirmId, setConfirmId] = useState<number | null>(null);
  const [bulk, setBulk] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function run(fn: () => Promise<void>) {
    setBusy(true);
    try { await fn(); setError(null); onChanged(); } catch (e) { setError(errorText(e)); } finally { setBusy(false); }
  }

  const keepOneOff = (p: Project) => run(async () => {
    await api.reassignProject(p.id, null);
    toast(`“${p.name}” kept as a one-off job`);
  });
  const move = (p: Project, to: number) => run(async () => {
    await api.reassignProject(p.id, to);
    toast(`“${p.name}” moved`);
  });
  const remove = (p: Project) => run(async () => {
    await api.deleteProject(p.id);
    setConfirmId(null);
    toast(`Deleted “${p.name}”`);
  });
  const keepAll = () => run(async () => {
    const n = await api.detachCustomerProjects(customer.id);
    setBulk(false);
    toast(`${n} project${n === 1 ? "" : "s"} kept as one-off jobs`);
  });
  async function deleteCustomer() {
    setBusy(true);
    try { await api.deleteCustomer(customer.id); toast(`Deleted ${customer.name}`); onDeleted(); }
    catch (e) { setError(errorText(e)); } finally { setBusy(false); }
  }

  return (
    <Modal title={`${customer.name} still has projects`} onClose={onClose} wide>
      <div className="form">
        <p>
          A customer can't be deleted while projects are linked to them. Nothing is deleted automatically.
          For each project, choose what should happen to it first:
        </p>
        <ul className="muted small hints">
          <li><strong>Keep as one-off job:</strong> the project stays, with {customer.name}'s contact details copied onto it.</li>
          <li><strong>Move to…:</strong> the project is linked to a different customer.</li>
          <li><strong>Delete project:</strong> permanently deletes that project.</li>
        </ul>
        <div className="inuse-list">
          {projects.length === 0 && <p className="ok">All projects have been dealt with. {customer.name} can now be deleted.</p>}
          {projects.map((p) => (
            <div key={p.id} className="inuse-row">
              <div className="inuse-name">
                <strong>{p.name}</strong>
                <span className="muted small">{roomLabel(p.roomType)}</span>
              </div>
              <div className="inuse-actions">
                <button className="btn sm" disabled={busy} onClick={() => void keepOneOff(p)}>Keep as one-off job</button>
                {others.length > 0 && (
                  <select className="input sm" value="" disabled={busy} aria-label={`Move ${p.name} to another customer`}
                    onChange={(e) => e.target.value && void move(p, Number(e.target.value))}>
                    <option value="">Move to…</option>
                    {others.map((o) => <option key={o.id} value={o.id}>{o.name}</option>)}
                  </select>
                )}
                {confirmId === p.id ? (
                  <>
                    <button className="btn sm danger-solid" disabled={busy} onClick={() => void remove(p)}>Confirm delete</button>
                    <button className="btn sm" onClick={() => setConfirmId(null)}>Cancel</button>
                  </>
                ) : (
                  <button className="btn sm danger" disabled={busy} onClick={() => setConfirmId(p.id)}>Delete project</button>
                )}
              </div>
            </div>
          ))}
        </div>
        {projects.length > 1 && (bulk ? (
          <div className="notice">
            <p>Keep all {projects.length} projects as one-off jobs with {customer.name}'s details copied onto each? No project is deleted.</p>
            <div className="modal-foot">
              <button className="btn sm" onClick={() => setBulk(false)}>Cancel</button>
              <button className="btn sm primary" disabled={busy} onClick={() => void keepAll()}>Keep all as one-off jobs</button>
            </div>
          </div>
        ) : (
          <button className="btn" disabled={busy} onClick={() => setBulk(true)}>Keep all as one-off jobs…</button>
        ))}
        {error && <p className="error">{error}</p>}
        <footer className="modal-foot">
          <button className="btn" onClick={onClose}>Close</button>
          <button className="btn danger-solid" disabled={busy || projects.length > 0} onClick={() => void deleteCustomer()}>
            Delete customer
          </button>
        </footer>
      </div>
    </Modal>
  );
}
