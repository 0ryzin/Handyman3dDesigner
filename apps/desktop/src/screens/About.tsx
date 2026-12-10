import { AppInfo } from "../api";
import { Logo } from "../components/Logo";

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
        <p>This is an internal development build, not the first release. It includes customers, projects (saved on this computer) and a sample product catalogue for B&amp;Q, Howdens, IKEA and Wickes. Room design, 2D and 3D editing, product placement and the basket come in later builds.</p>
        <p className="muted small">Sample products are made up for testing. They are not real retailer products or prices.</p>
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
        <h3>Your data</h3>
        <p className="mono small">{info.dataPath}</p>
        <p className="muted small">Projects and customers are stored on this computer only. Uninstalling keeps them unless you choose to delete app data during uninstall.</p>
      </div>
    </div>
  );
}
