import { useState } from "react";
import { api, errorText, Project, roomLabel } from "../api";
import { CatalogueBrowser } from "../components/CatalogueBrowser";
import { Icon } from "../components/Icon";

export function ProjectScreen({ project, onBack, onChanged, onDeleted }: {
  project: Project; onBack: () => void; onChanged: (p: Project) => void; onDeleted: () => void;
}) {
  const [renaming, setRenaming] = useState(false);
  const [name, setName] = useState(project.name);
  const [error, setError] = useState<string | null>(null);

  async function rename() {
    try { onChanged(await api.renameProject(project.id, name)); setRenaming(false); setError(null); }
    catch (e) { setError(errorText(e)); }
  }
  async function remove() {
    if (!window.confirm(`Delete the project "${project.name}"? This cannot be undone.`)) return;
    try { await api.deleteProject(project.id); onDeleted(); } catch (e) { setError(errorText(e)); }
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
            <span className="muted small">{project.customerName} · {roomLabel(project.roomType)}</span>
          </div>
        )}
        <div className="spacer" />
        {!renaming && <button className="btn sm" onClick={() => setRenaming(true)}>Rename</button>}
        <button className="btn sm danger" onClick={remove}>Delete</button>
      </header>
      {error && <p className="error pad">{error}</p>}
      <div className="ws-body">
        <aside className="ws-left">
          <h2 className="panel-title">Products</h2>
          <CatalogueBrowser roomType={project.roomType} compact />
        </aside>
        <section className="ws-centre">
          <div className="coming">
            <Icon name="box" size={44} />
            <h2>Room design is not in this build yet</h2>
            <p className="muted">Development build 1 covers projects, customers and the catalogue. The next builds add:</p>
            <ul>
              <li>Creating the room from exact measurements or a template</li>
              <li>Doors and windows</li>
              <li>The 3D room and the 2D floor plan</li>
              <li>Placing products, the live total and the basket</li>
            </ul>
          </div>
        </section>
      </div>
    </div>
  );
}
