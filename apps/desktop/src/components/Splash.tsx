import { DrawnLogo } from "./Logo";

/** Start-up screen: shows what is being prepared and how far along it is. */
export function Splash({ leaving, error, step, progress, onSkip }: { leaving: boolean; error: string | null; step?: string; progress?: number; onSkip?: () => void }) {
  return (
    <div className={`splash ${leaving ? "splash-leave" : ""}`} onClick={onSkip}>
      <div className="splash-inner">
        <DrawnLogo size={88} />
        <h1 className="splash-title">Handyman 3D Designer</h1>
        <p className="splash-sub">Room design and costing</p>
        {error ? (
          <p className="splash-error">{error}</p>
        ) : (
          <>
            <div className="splash-progress" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round((progress ?? 0) * 100)}>
              <span style={{ width: `${Math.round((progress ?? 0) * 100)}%` }} />
            </div>
            <p className="splash-step">{step ?? "Starting…"}</p>
          </>
        )}
      </div>
    </div>
  );
}
