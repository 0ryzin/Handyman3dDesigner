import { useEffect, useState } from "react";
import { api } from "../api";
import { framePerf } from "./Viewport3D";

export const SMOOTHNESS_KEY = "h3d.smoothness";
export function smoothnessOn(): boolean {
  try { return localStorage.getItem(SMOOTHNESS_KEY) === "1"; } catch { return false; }
}

/**
 * A small readout in the corner of the 3D view (turned on in Help): how long each picture takes to
 * draw while the view moves, roughly how many pictures a second that allows, how much is drawn, and
 * how long the room took to build. For checking how the app runs on a particular computer.
 */
export function SmoothnessReadout() {
  const [t, setT] = useState({ ms: 0, fps: 0, calls: 0, tris: 0, build: 0 });
  useEffect(() => {
    const iv = window.setInterval(async () => {
      const xs = framePerf.times.slice(-30).sort((a, b) => a - b);
      const ms = xs.length ? xs[Math.floor(xs.length / 2)] : 0;
      let build = 0;
      try { build = (await api.perfInfo()).lastBuildMs; } catch { /* not available */ }
      setT({ ms, fps: ms > 0 ? Math.min(240, Math.round(1000 / ms)) : 0, calls: framePerf.calls, tris: framePerf.tris, build });
    }, 700);
    return () => window.clearInterval(iv);
  }, []);
  return (
    <div className="smoothness" aria-live="off">
      <strong>{t.ms ? `${t.ms.toFixed(1)} ms` : "—"}</strong> per picture{t.fps ? ` (up to ${t.fps} a second)` : ""}
      <span>{t.calls} draws · {Math.round(t.tris / 1000)}k triangles · room built in {t.build} ms</span>
    </div>
  );
}
