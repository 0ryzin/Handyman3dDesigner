import { useEffect, useState } from "react";
import { api, errorText, ProductConfig, Project, roomLabel, ShopEntry } from "../api";
import { Modal } from "../components/Modal";
import { ShopBrowser } from "../components/ShopBrowser";

/**
 * Shop Products: real B&Q, IKEA and Wickes products built into the app. Browse by room and
 * category, compare the retailer's photo with how it will look in the room, then add it to My
 * Catalogue or straight into a room.
 */
export function ShopScreen({ onPlace }: { onPlace: (project: Project, config: ProductConfig) => void }) {
  const [choosing, setChoosing] = useState<{ config: ProductConfig; entry: ShopEntry } | null>(null);
  return (
    <div className="page shop">
      <header className="page-head">
        <div>
          <h1>Shop Products</h1>
          <p className="muted">Real products from B&Q, IKEA, Wickes and Howdens with their sizes checked on the retailers' own pages, and the date each price was checked (Howdens trade prices aren't public, so they show as unconfirmed). Open one to see how it will look in a room.</p>
        </div>
      </header>
      <ShopBrowser onAddToRoom={(config, entry) => setChoosing({ config, entry })} />
      {choosing && <ProjectPicker entry={choosing.entry} onClose={() => setChoosing(null)} onPick={(p) => { setChoosing(null); onPlace(p, choosing.config); }} />}
    </div>
  );
}

function ProjectPicker({ entry, onPick, onClose }: { entry: ShopEntry; onPick: (p: Project) => void; onClose: () => void }) {
  const [projects, setProjects] = useState<Project[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => { api.listProjects().then(setProjects).catch((e) => setError(errorText(e))); }, []);
  const suits = (p: Project) => p.roomType === entry.room;
  const sorted = (projects ?? []).slice().sort((a, b) => Number(suits(b)) - Number(suits(a)));
  return (
    <Modal title="Which room should it go in?" onClose={onClose}>
      <div className="form">
        <p className="small"><strong>{entry.name}</strong> has been added to My Catalogue. Choose the project to put it in; its options open there so you can place it.</p>
        {error && <p className="problem">{error}</p>}
        {projects === null ? <p className="muted">Loading…</p> : projects.length === 0 ? <p className="muted">There are no projects yet. Make one under Projects first.</p> : (
          <div className="pick-list">
            {sorted.map((p) => (
              <button key={p.id} className="pick-row" onClick={() => onPick(p)}>
                <strong>{p.name}</strong>
                <span className="muted small">{p.customerName ? `${p.customerName} · ` : ""}{roomLabel(p.roomType)}{suits(p) ? "" : " (a different kind of room)"}</span>
              </button>
            ))}
          </div>
        )}
        <footer className="modal-foot"><button className="btn" onClick={onClose}>Cancel</button></footer>
      </div>
    </Modal>
  );
}
