import { useEffect, useState } from "react";
import { api } from "../api";
import { Icon } from "./Icon";

const cache = new Map<string, string>();

/**
 * A product picture: your own stored photo first; otherwise the retailer's picture, loaded live
 * from their website (never downloaded or saved) when pictures are allowed for that retailer;
 * otherwise a neutral placeholder.
 */
export function ProductImage({ file, url = "", allowUrl = true, size = 40, className = "", credit }: {
  file: string; url?: string; allowUrl?: boolean; size?: number; className?: string; credit?: string;
}) {
  const [src, setSrc] = useState<string>(file ? cache.get(file) ?? "" : "");
  const [broken, setBroken] = useState(false);
  useEffect(() => {
    let alive = true;
    setBroken(false);
    if (!file) { setSrc(""); return; }
    const hit = cache.get(file);
    if (hit !== undefined) { setSrc(hit); return; }
    api.productImage(file).then((u) => { if (u) cache.set(file, u); if (alive) setSrc(u); }).catch(() => alive && setSrc(""));
    return () => { alive = false; };
  }, [file, url]);
  if (src) return <img className={`pimg ${className}`} src={src} alt="" draggable={false} />;
  if (url && allowUrl && !broken) {
    return (
      <span className={`pimg-wrap ${className}`}>
        <img className={`pimg ${className}`} src={url} alt="" draggable={false} referrerPolicy="no-referrer" loading="lazy" onError={() => setBroken(true)} />
        {credit && <span className="pimg-credit">{credit}</span>}
      </span>
    );
  }
  return <div className={`pimg empty ${className}`} aria-label="No photo"><Icon name="image" size={size} stroke={1.4} /></div>;
}
