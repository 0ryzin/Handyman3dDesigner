import { useEffect, useState } from "react";
import { api, errorText, ProductConfig, Project, roomLabel } from "../api";
import { ConfirmDialog } from "../components/ConfirmDialog";
import { useToast } from "../components/Toast";
import { CatalogueBrowser } from "../components/CatalogueBrowser";
import { Icon } from "../components/Icon";
import { BasketPanel } from "../components/BasketPanel";
import { DesignWorkspace } from "../design/DesignWorkspace";

export function ProjectScreen({ project, onBack, onChanged, onDeleted, pending, onPendingUsed }: {
  project: Project; onBack: () => void; onChanged: (p: Project) => void; onDeleted: () => void;
  pending?: ProductConfig | null; onPendingUsed?: () => void;
}) {
  const [renaming, setRenaming] = useState(false);
  const [name, setName] = useState(project.name);
  const [error, setError] = useState<string | null>(null);
  const [confirmDel, setConfirmDel] = useState(false);
  const [busy, setBusy] = useState(false);
  const [tab, setTab] = useState<"design" | "products" | "basket">("design");
  const [basketVersion, setBasketVersion] = useState(0);
  const [basketCount, setBasketCount] = useState(0);
  const toast = useToast();

  useEffect(() => { api.basketCount(project.id).then(setBasketCount).catch(() => undefined); }, [project.id, basketVersion]);

  async function rename() {
    try { onChanged(await api.renameProject(project.id, name)); setRenaming(false); setError(null); }
    catch (e) { setError(errorText(e)); }
  }
  async function remove() {
    setBusy(true);
    try { await api.deleteProject(project.id); toast(`Deleted “${project.name}”`); onDeleted(); }
    catch (e) { setError(errorText(e)); setConfirmDel(false); }
    finally { setBusy(false); }
  }
  async function saveCustomer() {
    try {
      const c = await api.saveProjectAsCustomer(project.id);
      onChanged(await api.openProject(project.id));
      toast(`Saved ${c.name} as a customer`);
    } catch (e) { setError(errorText(e)); }
  }

  return (
    <div className="workspace">
      <header className="ws-head">
        <button className="icon-btn" onClick={onBack} aria-label="Back to projects"><Icon name="back" /></button>
        <div className={`room-badge sm room-${project.roomType}`}><Icon name={project.roomType} size={18} /></div>
        {renaming ? (
          <span className="rename">
            <input className="input" value={name} onChange={(e) => setName(e.target.value)} autoFocus
              onKeyDown={(e) => e.key === "Enter" && rename()} />
            <button className="btn primary sm" onClick={rename}>Save</button>
            <button className="btn sm" onClick={() => { setRenaming(false); setName(project.name); }}>Cancel</button>
          </span>
        ) : (
          <div className="ws-title">
            <h1>{project.name}</h1>
            <span className="muted small">{project.customerName}{project.isOneOff && <span className="tag">One-off job</span>} · {roomLabel(project.roomType)}</span>
          </div>
        )}
        <div className="spacer" />
        {project.isOneOff && <button className="btn sm" onClick={saveCustomer}>Save as customer</button>}
        {!renaming && <button className="btn sm" onClick={() => setRenaming(true)}>Rename</button>}
        <button className="btn sm danger" onClick={() => setConfirmDel(true)}>Delete</button>
      </header>
      {error && <p className="error pad">{error}</p>}
      {confirmDel && (
        <ConfirmDialog title="Delete this project?" confirmLabel="Delete project" danger busy={busy}
          onConfirm={remove} onCancel={() => setConfirmDel(false)}>
          <div className="who">
            <div className={`room-badge room-${project.roomType}`}><Icon name={project.roomType} size={26} /></div>
            <div>
              <strong>{project.name}</strong>
              <span className="muted small">{roomLabel(project.roomType)} · for {project.customerName}{project.isOneOff ? " (one-off job)" : ""}</span>
            </div>
          </div>
          <p>This permanently deletes the project and everything saved in it. It can't be undone.</p>
          <p className="muted small">{project.isOneOff ? "This was a one-off job, so its contact details are deleted with it." : `${project.customerName} is not deleted and stays in your customers.`}</p>
        </ConfirmDialog>
      )}
      <div className="ws-tabs" role="tablist">
        <button role="tab" aria-selected={tab === "design"} className={tab === "design" ? "on" : ""} onClick={() => setTab("design")}>
          <Icon name="design" size={16} /> Room design
        </button>
        <button role="tab" aria-selected={tab === "products"} className={tab === "products" ? "on" : ""} onClick={() => setTab("products")}>
          <Icon name="catalogue" size={16} /> Products
        </button>
        <button role="tab" aria-selected={tab === "basket"} className={tab === "basket" ? "on" : ""} onClick={() => setTab("basket")}>
          <Icon name="cart" size={16} /> Basket{basketCount > 0 && <span className="badge">{basketCount}</span>}
        </button>
      </div>
      <div className="ws-main">
        {tab === "design" && <DesignWorkspace project={project} pending={pending} onPendingUsed={onPendingUsed} />}
        {tab === "products" && (
          <div className="ws-scroll">
            <p className="muted small pad">Placing products in the 3D room comes in the next builds. For now you can add products to this project's basket.</p>
            <CatalogueBrowser project={project} onBasketChanged={() => setBasketVersion((v) => v + 1)} />
          </div>
        )}
        {tab === "basket" && (
          <div className="ws-scroll">
            <BasketPanel project={project} version={basketVersion} onChanged={setBasketCount} onBrowse={() => setTab("products")} />
          </div>
        )}
      </div>
    </div>
  );
}
