import { useEffect, useState } from "react";
import { api, errorText, Product, Project, roomLabel } from "../api";
import { Modal } from "./Modal";
import { useToast } from "./Toast";

/** Used from the main Catalogue, where no project is open yet. */
export function AddToProjectDialog({ product, onClose }: { product: Product; onClose: () => void }) {
  const [projects, setProjects] = useState<Project[] | null>(null);
  const [projectId, setProjectId] = useState<number | null>(null);
  const [qty, setQty] = useState(1);
  const [error, setError] = useState<string | null>(null);
  const toast = useToast();

  useEffect(() => {
    api.listProjects("", "recent").then((p) => { setProjects(p); if (p[0]) setProjectId(p[0].id); }).catch((e) => setError(errorText(e)));
  }, []);

  async function add() {
    if (projectId == null) return;
    try {
      await api.addToBasket(projectId, product.id, qty);
      const p = projects?.find((x) => x.id === projectId);
      toast(`Added ${qty} × ${product.name} to “${p?.name ?? "project"}”`);
      onClose();
    } catch (e) { setError(errorText(e)); }
  }

  return (
    <Modal title="Add to a project's basket" onClose={onClose}>
      <div className="form">
        <p><strong>{product.name}</strong></p>
        {projects && projects.length === 0 && <p className="muted">There are no projects yet. Create a project first, then add products to it.</p>}
        {projects && projects.length > 0 && (
          <>
            <label>Project
              <select className="input" value={projectId ?? ""} onChange={(e) => setProjectId(Number(e.target.value))}>
                {projects.map((p) => <option key={p.id} value={p.id}>{p.name} · {roomLabel(p.roomType)} · {p.customerName}</option>)}
              </select>
            </label>
            <label>Quantity
              <input className="input narrow" type="number" min={1} max={9999} value={qty}
                onChange={(e) => setQty(Math.min(9999, Math.max(1, Math.round(Number(e.target.value) || 1))))} />
            </label>
          </>
        )}
        {error && <p className="error">{error}</p>}
        <footer className="modal-foot">
          <button className="btn" onClick={onClose}>Cancel</button>
          <button className="btn primary" disabled={projectId == null} onClick={add}>Add to Basket</button>
        </footer>
      </div>
    </Modal>
  );
}
