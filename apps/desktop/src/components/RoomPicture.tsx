/** Small flat illustrations of each room type, used on the home screen and in "New project". */
export function RoomPicture({ type, className }: { type: string; className?: string }) {
  return (
    <svg viewBox="0 0 120 80" className={`room-pic ${className ?? ""}`} aria-hidden="true">
      <rect x="0" y="0" width="120" height="80" rx="10" className="rp-bg" />
      <rect x="0" y="62" width="120" height="18" className="rp-floor" />
      {type === "kitchen" && (
        <g>
          <rect x="14" y="14" width="40" height="16" rx="2" className="rp-unit" />
          <rect x="66" y="14" width="40" height="16" rx="2" className="rp-unit" />
          <rect x="12" y="38" width="96" height="5" rx="1" className="rp-top" />
          <rect x="14" y="43" width="92" height="21" rx="1" className="rp-unit" />
          <line x1="44" y1="43" x2="44" y2="64" className="rp-line" />
          <line x1="76" y1="43" x2="76" y2="64" className="rp-line" />
          <rect x="50" y="35" width="20" height="3" rx="1" className="rp-steel" />
          <path d="M88 38v-8h6" className="rp-tap" />
        </g>
      )}
      {type === "bathroom" && (
        <g>
          <rect x="10" y="22" width="48" height="40" className="rp-tile" />
          <path d="M8 44h56v6a12 12 0 0 1-12 12H20A12 12 0 0 1 8 50z" className="rp-white" />
          <path d="M16 44V30a5 5 0 0 1 10 0" className="rp-tap" />
          <rect x="78" y="30" width="14" height="10" rx="2" className="rp-white" />
          <path d="M76 44h22v4a10 10 0 0 1-10 10h-2a10 10 0 0 1-10-10z" className="rp-white" />
          <rect x="82" y="58" width="10" height="6" className="rp-white" />
        </g>
      )}
      {type === "bedroom" && (
        <g>
          <rect x="22" y="26" width="76" height="14" rx="4" className="rp-head" />
          <rect x="18" y="40" width="84" height="16" rx="3" className="rp-white" />
          <rect x="18" y="48" width="84" height="12" rx="3" className="rp-cover" />
          <rect x="28" y="36" width="24" height="8" rx="3" className="rp-pillow" />
          <rect x="68" y="36" width="24" height="8" rx="3" className="rp-pillow" />
          <rect x="104" y="44" width="12" height="18" rx="1" className="rp-unit" />
        </g>
      )}
      {type === "utility" && (
        <g>
          <rect x="18" y="26" width="34" height="38" rx="3" className="rp-white" />
          <circle cx="35" cy="47" r="10" className="rp-steel" />
          <circle cx="35" cy="47" r="6" className="rp-glass" />
          <rect x="58" y="38" width="46" height="5" rx="1" className="rp-top" />
          <rect x="60" y="43" width="42" height="21" rx="1" className="rp-unit" />
          <rect x="66" y="12" width="32" height="18" rx="2" className="rp-unit" />
        </g>
      )}
      {type !== "kitchen" && type !== "bathroom" && type !== "bedroom" && type !== "utility" && (
        <g>
          <rect x="22" y="36" width="76" height="20" rx="5" className="rp-cover" />
          <rect x="16" y="40" width="12" height="22" rx="4" className="rp-cover" />
          <rect x="92" y="40" width="12" height="22" rx="4" className="rp-cover" />
          <rect x="28" y="30" width="64" height="12" rx="4" className="rp-head" />
          <rect x="46" y="12" width="28" height="16" rx="1" className="rp-frame" />
        </g>
      )}
    </svg>
  );
}
