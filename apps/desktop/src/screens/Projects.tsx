import { useEffect, useState } from "react";
import { ago, api, errorText, Project, roomLabel } from "../api";
import { Icon } from "../components/Icon";
import { NewProjectDialog } from "./NewProjectDialog";

export function ProjectsScreen({ onOpen }: { onOpen: (p: Project) => void }) {
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState("recent");
  const [projects, setProjects] = useState<Project[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);

  useEffect(() => {
    let alive = true;
    api.listProjects(query, sort)
      .then((p) => alive && (setProjects(p), setError(null)))
      .catch((e) => alive && setError(errorText(e)));
    return () => { alive = false; };
  }, [query, sort]);

  return (
    <div className="page">
      <header className="page-head">
        <div>
          <h1>Projects</h1>
          <p className="muted">Every design belongs to a customer. Open one to continue where you left off.</p>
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
          <button key={p.id} className="project-card" onClick={() => onOpen(p)}>
            <div className={`room-badge room-${p.roomType}`}><Icon name={p.roomType} size={26} /></div>
            <div className="project-card-body">
              <h3>{p.name}</h3>
              <p>{p.customerName}</p>
              <p className="muted small">{roomLabel(p.roomType)} · Edited {ago(p.lastOpenedAt ?? p.updatedAt)}</p>
            </div>
          </button>
        ))}
      </div>

      {creating && (
        <NewProjectDialog onClose={() => setCreating(false)}
          onCreated={(p) => { setCreating(false); onOpen(p); }} />
      )}
    </div>
  );
}
