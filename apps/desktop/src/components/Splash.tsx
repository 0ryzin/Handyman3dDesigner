import { Logo } from "./Logo";

export function Splash({ leaving, error }: { leaving: boolean; error: string | null }) {
  return (
    <div className={`splash ${leaving ? "splash-leave" : ""}`}>
      <div className="splash-inner">
        <Logo size={88} />
        <h1>Handyman 3D Designer</h1>
        <p className="splash-sub">Room design and costing</p>
        {error ? (
          <p className="splash-error">{error}</p>
        ) : (
          <div className="splash-bar"><span /></div>
        )}
      </div>
    </div>
  );
}
