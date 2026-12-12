import { useCallback, useEffect, useState } from "react";
import { ago, api, errorText, Project, roomLabel } from "../api";
import { ConfirmDialog } from "../components/ConfirmDialog";
import { ContextMenu } from "../components/ContextMenu";
import { Icon } from "../components/Icon";
import { useToast } from "../components/Toast";
import { NewProjectDialog } from "./NewProjectDialog";
import { RoomPicture } from "../components/RoomPicture";

export function ProjectsScreen({ onOpen }: { onOpen: (p: Project) => void }) {
  const toast = useToast();
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState("recent");
  const [projects, setProjects] = useState<Project[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);
  const [menu, setMenu] = useState<{ p: Project; x: number; y: number } | null>(null);
  const [deleting, setDeleting] = useState<Project | null>(null);
  const [busy, setBusy] = useState(false);
  const [deleteError, setDeleteError] = useState<string | null>(null);
  const closeMenu = useCallback(() => setMenu(null), []);
  const last = projects && projects.length > 0
    ? [...projects].sort((a, b) => Math.max(b.lastOpenedAt ?? 0, b.updatedAt) - Math.max(a.lastOpenedAt ?? 0, a.updatedAt))[0]
    : null;

  useEffect(() => {
    let alive = true;
    api.listProjects(query, sort)
      .then((p) => alive && (setProjects(p), setError(null)))
      .catch((e) => alive && setError(errorText(e)));
    return () => { alive = false; };
  }, [query, sort]);

  async function confirmDelete() {
    if (!deleting) return;
    setBusy(true);
    try {
      await api.deleteProject(deleting.id);
      setProjects((list) => list?.filter((p) => p.id !== deleting.id) ?? null);
      toast(`Deleted “${deleting.name}”`);
      setDeleting(null);
      setDeleteError(null);
    } catch (e) {
      setDeleteError(errorText(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="page">
      <header className="page-head">
        <div>
          <h1>Projects</h1>
          <p className="muted">Every design belongs to a customer or a one-off job. Open one to continue where you left off.</p>
        </div>
        <button className="btn primary" onClick={() => setCreating(true)}>
          <Icon name="plus" size={18} /> New project
        </button>
      </header>

      <div className="toolbar">
        <label className="search">
          <Icon name="search" size={18} />
          <input placeholder="Search projects, customers or room types" value={query}
            onChange={(e) => setQuery(e.target.value)} />
        </label>
        <label className="select">
          Sort
          <select value={sort} onChange={(e) => setSort(e.target.value)}>
            <option value="recent">Last edited</option>
            <option value="name">Project name</option>
            <option value="customer">Customer</option>
          </select>
        </label>
      </div>

      {error && <p className="error">{error}</p>}
      {!query && last && (
        <div className="continue-card" role="button" tabIndex={0} onClick={() => onOpen(last)} onKeyDown={(e) => e.key === "Enter" && onOpen(last)}>
          <RoomPicture type={last.roomType} />
          <div className="continue-text">
            <span className="muted small">Pick up where you left off</span>
            <strong>{last.name}</strong>
            <span className="muted small">{roomLabel(last.roomType)} · {last.customerName} · edited {ago(last.lastOpenedAt ?? last.updatedAt)}</span>
          </div>
          <span className="spacer" />
          <button className="btn primary" onClick={(e) => { e.stopPropagation(); onOpen(last); }}>Continue <Icon name="open" size={16} /></button>
        </div>
      )}
      {projects && projects.length === 0 && (
        <div className="empty">
          <Icon name="projects" size={40} />
          <h2>{query ? "No matching projects" : "No projects yet"}</h2>
          <p className="muted">{query ? "Try a different search." : "Create your first project to get started."}</p>
          {!query && <button className="btn primary" onClick={() => setCreating(true)}>New project</button>}
        </div>
      )}
      <div className="card-grid">
        {projects?.map((p) => (
          <div key={p.id} className="project-card" role="button" tabIndex={0}
            onClick={() => onOpen(p)}
            onKeyDown={(e) => {
              if (e.key === "Enter") onOpen(p);
              if (e.key === "Delete") setDeleting(p);
            }}
            onContextMenu={(e) => { e.preventDefault(); setMenu({ p, x: e.clientX, y: e.clientY }); }}>
            <div className={`room-badge room-${p.roomType}`}><Icon name={p.roomType} size={26} /></div>
            <div className="project-card-body">
              <h3>{p.name}</h3>
              <p>{p.customerName}{p.isOneOff && <span className="tag">One-off</span>}</p>
              <p className="muted small">{roomLabel(p.roomType)} · Edited {ago(p.lastOpenedAt ?? p.updatedAt)}</p>
            </div>
            <button className="icon-btn card-menu" aria-label={`Actions for ${p.name}`}
              onClick={(e) => {
                e.stopPropagation();
                const r = e.currentTarget.getBoundingClientRect();
                setMenu({ p, x: r.right - 170, y: r.bottom + 4 });
              }}>
              <Icon name="more" stroke={3} />
            </button>
          </div>
        ))}
      </div>

      {menu && (
        <ContextMenu x={menu.x} y={menu.y} onClose={closeMenu} items={[
          { label: "Open project", onClick: () => onOpen(menu.p) },
          { label: "Delete project…", danger: true, onClick: () => { setDeleteError(null); setDeleting(menu.p); } },
        ]} />
      )}

      {deleting && (
        <ConfirmDialog title="Delete this project?" confirmLabel="Delete project" danger busy={busy}
          error={deleteError} onConfirm={confirmDelete} onCancel={() => setDeleting(null)}>
          <div className="who">
            <div className={`room-badge room-${deleting.roomType}`}><Icon name={deleting.roomType} size={26} /></div>
            <div>
              <strong>{deleting.name}</strong>
              <span className="muted small">{roomLabel(deleting.roomType)} · for {deleting.customerName}{deleting.isOneOff ? " (one-off job)" : ""}</span>
            </div>
          </div>
          <p>This permanently deletes the project and everything saved in it. It can't be undone.</p>
          <p className="muted small">
            {deleting.isOneOff
              ? "This was a one-off job, so its contact details are deleted with it."
              : `${deleting.customerName} is not deleted and stays in your customers.`}
          </p>
        </ConfirmDialog>
      )}

      {creating && (
        <NewProjectDialog onClose={() => setCreating(false)}
          onCreated={(p) => { setCreating(false); onOpen(p); }} />
      )}
    </div>
  );
}
