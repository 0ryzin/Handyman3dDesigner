import { useState } from "react";
import { AppInfo } from "../api";
import { Logo } from "../components/Logo";
import { openTour } from "../components/Tutorial";
import { SMOOTHNESS_KEY, smoothnessOn } from "../design/Smoothness";

function SmoothnessToggle() {
  const [on, setOn] = useState(smoothnessOn());
  return (
    <label className="check">
      <input type="checkbox" checked={on} onChange={(e) => { setOn(e.target.checked); try { localStorage.setItem(SMOOTHNESS_KEY, e.target.checked ? "1" : "0"); } catch { /* not kept */ } }} />
      Show how smoothly the 3D view runs (a small readout in its corner)
    </label>
  );
}

export function AboutScreen({ info }: { info: AppInfo }) {
  const engine = "Ok" in info.engine ? info.engine.Ok : null;
  const engineErr = "Err" in info.engine ? info.engine.Err : null;
  return (
    <div className="page narrow">
      <div className="about-head">
        <Logo size={64} />
        <div>
          <h1>{info.name}</h1>
          <p className="muted">Version {info.version} · {info.buildLabel}</p>
        </div>
      </div>
      <div className="card">
        <h3>This build</h3>
        <p>This is a development build, not the first release. It has customers and projects (saved on this computer), room design in 2D and 3D with real retailer products, a basket and quote for each project, customer proposals and final renders. Products are drawn from each retailer's stated details; where something isn't stated the product's note says so.</p>
      </div>
      <div className="card">
        <h3>Measurement engine check</h3>
        {engine ? (
          <p>Working. A {engine.widthMm / 1000} × {engine.depthMm / 1000} m test room solved with {engine.walls} walls, floor area {engine.floorAreaM2.toFixed(2)} m², volume {engine.volumeM3.toFixed(2)} m³.</p>
        ) : (
          <p className="error">Engine check failed: {engineErr}</p>
        )}
      </div>
      <div className="card">
        <h3>Getting started</h3>
        <p className="small">A short tour in eight steps: starting a project, measuring the room, plan and 3D, finding and placing products, finishes, Smart Cut, Smart Fit and Smart Paint, and the customer proposal.</p>
        <div><button className="btn primary" onClick={openTour}>Show the tour</button></div>
      </div>
      <div className="card">
        <h3>Checking smoothness on this computer</h3>
        <p className="small">Turn this on, open a room in 3D and turn the view. The corner shows how long each picture takes while the view moves (under 17 ms is about 60 pictures a second, under 33 ms about 30), how much is drawn and how long the room took to build. Try it with Standard and High quality.</p>
        <SmoothnessToggle />
      </div>
      <div className="card">
        <h3>Your data</h3>
        <p className="mono small">{info.dataPath}</p>
        <p className="muted small">Projects and customers are stored on this computer only. Uninstalling keeps them unless you choose to delete app data during uninstall.</p>
      </div>
    </div>
  );
}
