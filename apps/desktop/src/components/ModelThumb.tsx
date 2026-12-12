import { useEffect, useState } from "react";
import { ProductConfig } from "../api";
import { modelThumb } from "../design/thumbnails";

/** The product's own generated model as a picture, labelled so it's never mistaken for a photo. */
export function ModelThumb({ config, className = "", label = "Model" }: { config: ProductConfig; className?: string; label?: string }) {
  const [src, setSrc] = useState("");
  useEffect(() => {
    let alive = true;
    modelThumb(config).then((u) => alive && setSrc(u));
    return () => { alive = false; };
  }, [JSON.stringify(config)]); // eslint-disable-line react-hooks/exhaustive-deps
  return (
    <span className={`model-thumb ${className}`}>
      {src ? <img src={src} alt="" draggable={false} /> : <span className="small muted">Drawing…</span>}
      <span className="model-tag">{label}</span>
    </span>
  );
}
