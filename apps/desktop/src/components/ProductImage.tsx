import { useEffect, useState } from "react";
import { api } from "../api";
import { Icon } from "./Icon";

const cache = new Map<string, string>();

/** A stored product photo, or a neutral placeholder when there is none. */
export function ProductImage({ file, size = 40, className = "" }: { file: string; size?: number; className?: string }) {
  const [src, setSrc] = useState<string>(file ? cache.get(file) ?? "" : "");
  useEffect(() => {
    let alive = true;
    if (!file) { setSrc(""); return; }
    const hit = cache.get(file);
    if (hit !== undefined) { setSrc(hit); return; }
    api.productImage(file).then((u) => { if (u) cache.set(file, u); if (alive) setSrc(u); }).catch(() => alive && setSrc(""));
    return () => { alive = false; };
  }, [file]);
  return src
    ? <img className={`pimg ${className}`} src={src} alt="" draggable={false} />
    : <div className={`pimg empty ${className}`} aria-label="No photo"><Icon name="image" size={size} stroke={1.4} /></div>;
}
