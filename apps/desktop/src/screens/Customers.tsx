import { useEffect, useState } from "react";
import { ago, api, Customer, CustomerInput, errorText, Project, roomLabel } from "../api";
import { Icon } from "../components/Icon";
import { ContextMenu } from "../components/ContextMenu";
import { ConfirmDialog } from "../components/ConfirmDialog";
import { useToast } from "../components/Toast";
import { CustomerInUseDialog } from "./CustomerInUseDialog";
import { NewProjectDialog } from "./NewProjectDialog";

const blank: CustomerInput = { id: null, name: "", phone: "", email: "", address: "", notes: "" };

export function CustomersScreen({ onOpenProject }: { onOpenProject: (p: Project) => void }) {
  const [query, setQuery] = useState("");
  const [customers, setCustomers] = useState<Customer[]>([]);
  const [form, setForm] = useState<CustomerInput | null>(null);
  const [projects, setProjects] = useState<Project[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const [newProject, setNewProject] = useState(false);
  const [tick, setTick] = useState(0);
  const [deleteStep, setDeleteStep] = useState<null | "confirm" | "inuse">(null);
  const [busy, setBusy] = useState(false);
  const [menu, setMenu] = useState<{ c: Customer; x: number; y: number } | null>(null);
  const toast = useToast();

  useEffect(() => { api.listCustomers(query).then(setCustomers).catch((e) => setError(errorText(e))); }, [query, tick]);
  useEffect(() => {
    if (!form?.id) { setProjects([]); return; }
    api.listProjects("", "recent").then((p) => setProjects(p.filter((x) => x.customerId === form.id))).catch(() => undefined);
  }, [form?.id, tick]);

  const set = (k: keyof CustomerInput) => (e: { target: { value: string } }) => {
    setSaved(false);
    setForm((f) => (f ? { ...f, [k]: e.target.value } : f));
  };

  async function save() {
    if (!form) return;
    try {
      const c = await api.saveCustomer(form);
      setForm({ ...c }); setError(null); setSaved(true); setTick((t) => t + 1);
    } catch (e) { setError(errorText(e)); }
  }
  function startDelete() {
    if (!form?.id) return;
    setDeleteStep(projects.length > 0 ? "inuse" : "confirm");
  }
  /** Right-click → Delete: same safeguards as the Delete button (projects are never deleted with the customer). */
  async function deleteFromMenu(c: Customer) {
    setForm({ ...c }); setError(null); setSaved(false);
    try {
      const all = await api.listProjects("", "recent");
      const mine = all.filter((x) => x.customerId === c.id);
      setProjects(mine);
      setDeleteStep(mine.length > 0 ? "inuse" : "confirm");
    } catch (e) { setError(errorText(e)); }
  }
  async function deleteNow() {
    if (!form?.id) return;
    setBusy(true);
    try {
      await api.deleteCustomer(form.id);
      toast(`Deleted ${form.name}`);
      setDeleteStep(null); setForm(null); setTick((t) => t + 1);
    } catch (e) {
      setDeleteStep(null); setError(errorText(e)); setTick((t) => t + 1);
    } finally { setBusy(false); }
  }

  return (
    <div className="page split">
      <section className="list-pane">
        <header className="page-head">
          <h1>Customers</h1>
          <button className="btn primary" onClick={() => { setForm({ ...blank }); setError(null); setSaved(false); }}>
            <Icon name="plus" size={18} /> New
          </button>
        </header>
        <label className="search">
          <Icon name="search" size={18} />
          <input placeholder="Search name, phone, email or address" value={query} onChange={(e) => setQuery(e.target.value)} />
        </label>
        <div className="list">
          {customers.length === 0 && <p className="muted pad">{query ? "No matching customers." : "No customers yet."}</p>}
          {customers.map((c) => (
            <button key={c.id} className={`list-item ${form?.id === c.id ? "on" : ""}`}
              onClick={() => { setForm({ ...c }); setError(null); setSaved(false); }}
              onContextMenu={(e) => { e.preventDefault(); setMenu({ c, x: e.clientX, y: e.clientY }); }}>
              <strong>{c.name}</strong>
              <span className="muted small">{c.projectCount} project{c.projectCount === 1 ? "" : "s"}{c.phone ? ` · ${c.phone}` : ""}</span>
            </button>
          ))}
        </div>
      </section>
      <section className="detail-pane">
        {!form ? (
          <div className="empty"><Icon name="customers" size={40} /><p className="muted">Choose a customer or add a new one.</p></div>
        ) : (
          <div className="form card">
            <h2>{form.id ? "Edit customer" : "New customer"}</h2>
            <label>Name<input className="input" value={form.name} onChange={set("name")} autoFocus={!form.id} /></label>
            <div className="row2">
              <label>Phone<input className="input" value={form.phone} onChange={set("phone")} /></label>
              <label>Email<input className="input" value={form.email} onChange={set("email")} /></label>
            </div>
            <label>Address<textarea className="input" rows={3} value={form.address} onChange={set("address")} /></label>
            <label>Notes<textarea className="input" rows={3} value={form.notes} onChange={set("notes")} /></label>
            {error && <p className="error">{error}</p>}
            <footer className="form-foot">
              {form.id && <button className="btn danger" onClick={startDelete}>Delete customer</button>}
              <div className="spacer" />
              {saved && <span className="ok">Saved</span>}
              <button className="btn primary" onClick={save}>Save</button>
            </footer>
            {form.id && (
              <div className="sub">
                <div className="sub-head">
                  <h3>Projects</h3>
                  <button className="btn sm" onClick={() => setNewProject(true)}><Icon name="plus" size={16} /> New project</button>
                </div>
                {projects.length === 0 && <p className="muted small">No projects for this customer yet.</p>}
                {projects.map((p) => (
                  <button key={p.id} className="list-item" onClick={() => onOpenProject(p)}>
                    <strong>{p.name}</strong>
                    <span className="muted small">{roomLabel(p.roomType)} · Edited {ago(p.lastOpenedAt ?? p.updatedAt)}</span>
                  </button>
                ))}
              </div>
            )}
          </div>
        )}
      </section>
      {menu && (
        <ContextMenu x={menu.x} y={menu.y} onClose={() => setMenu(null)} items={[
          { label: "Open", onClick: () => { setForm({ ...menu.c }); setError(null); setSaved(false); } },
          { label: "Delete customer…", danger: true, onClick: () => void deleteFromMenu(menu.c) },
        ]} />
      )}
      {deleteStep === "confirm" && form?.id && (
        <ConfirmDialog title="Delete this customer?" confirmLabel="Delete customer" danger busy={busy}
          onConfirm={deleteNow} onCancel={() => setDeleteStep(null)}>
          <div className="who">
            <div className="room-badge"><Icon name="customers" size={24} /></div>
            <div>
              <strong>{form.name}</strong>
              <span className="muted small">{[form.phone, form.email].filter(Boolean).join(" · ") || "No contact details"}</span>
            </div>
          </div>
          <p>This permanently removes the customer's saved details. They have no projects, so no project is affected.</p>
        </ConfirmDialog>
      )}
      {deleteStep === "inuse" && form?.id && (
        <CustomerInUseDialog customer={{ id: form.id, name: form.name }} projects={projects}
          others={customers.filter((c) => c.id !== form.id)}
          onChanged={() => setTick((t) => t + 1)} onClose={() => setDeleteStep(null)}
          onDeleted={() => { setDeleteStep(null); setForm(null); setTick((t) => t + 1); }} />
      )}
      {newProject && form?.id && (
        <NewProjectDialog customerId={form.id} onClose={() => setNewProject(false)}
          onCreated={(p) => { setNewProject(false); onOpenProject(p); }} />
      )}
    </div>
  );
}
