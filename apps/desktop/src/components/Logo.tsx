/**
 * The Handyman 3D Designer mark: a house whose walls are drawn as a floor plan (a doorway with its
 * door swing, and an inside wall), in the brand's navy, off-white and green.
 */
export function Logo({ size = 40 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 100 100" aria-hidden="true">
      <rect width="100" height="100" rx="22" fill="#060B16" />
      <polyline points="16,47 50,19 84,47" fill="none" stroke="#EEF1EC" strokeWidth="7.5" strokeLinecap="round" strokeLinejoin="round" />
      <path d="M27,46 V80 H34 M52,80 H73 V46" fill="none" stroke="#EEF1EC" strokeWidth="6.5" strokeLinecap="square" />
      <path d="M34,80 V62" stroke="#6FAE8C" strokeWidth="4" strokeLinecap="round" />
      <path d="M34,62 A18,18 0 0 1 52,80" fill="none" stroke="#6FAE8C" strokeWidth="2.6" />
      <path d="M56,50 V63 H70" fill="none" stroke="#568F72" strokeWidth="5" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

/**
 * The same mark drawn line by line, like a plan being sketched: roof, walls, the door and its
 * swing, then the inside wall (about 1.3 s). Used on the start-up screen only; it never delays
 * start-up (the screen leaves as soon as the app is ready) and is still for people who ask
 * their computer for less motion.
 */
export function DrawnLogo({ size = 88 }: { size?: number }) {
  const d = (delay: number, dur = 0.45) => ({ pathLength: 1, className: "logo-draw", style: { animationDelay: `${delay}s`, animationDuration: `${dur}s` } });
  return (
    <svg width={size} height={size} viewBox="0 0 100 100" aria-hidden="true" className="logo-drawn">
      <rect width="100" height="100" rx="22" fill="#060B16" className="logo-tile" />
      <polyline points="16,47 50,19 84,47" fill="none" stroke="#EEF1EC" strokeWidth="7.5" strokeLinecap="round" strokeLinejoin="round" {...d(0.15)} />
      <path d="M27,46 V80 H34 M52,80 H73 V46" fill="none" stroke="#EEF1EC" strokeWidth="6.5" strokeLinecap="square" {...d(0.5, 0.5)} />
      <path d="M34,80 V62" stroke="#6FAE8C" strokeWidth="4" strokeLinecap="round" {...d(0.95, 0.2)} />
      <path d="M34,62 A18,18 0 0 1 52,80" fill="none" stroke="#6FAE8C" strokeWidth="2.6" {...d(1.1, 0.3)} />
      <path d="M56,50 V63 H70" fill="none" stroke="#568F72" strokeWidth="5" strokeLinecap="round" strokeLinejoin="round" {...d(1.3, 0.3)} />
    </svg>
  );
}
