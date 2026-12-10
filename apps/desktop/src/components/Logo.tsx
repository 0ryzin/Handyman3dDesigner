export function Logo({ size = 40 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 100 100" aria-hidden="true">
      <rect width="100" height="100" rx="22" fill="#090F1C" />
      <polygon points="50,23 76,38 50,53 24,38" fill="#E8EDF2" />
      <polygon points="24,38 50,53 50,83 24,68" fill="#568F72" />
      <polygon points="76,38 50,53 50,83 76,68" fill="#3D6B55" />
    </svg>
  );
}
