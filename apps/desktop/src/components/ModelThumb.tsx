import { useEffect, useRef, useState } from "react";
import { ProductConfig } from "../api";
import { modelThumb } from "../design/thumbnails";

/** The product's own generated model as a picture, labelled so it's never mistaken for a photo. */
export function ModelThumb({ config, className = "", label = "Model" }: { config: ProductConfig; className?: string; label?: string }) {
  const [src, setSrc] = useState("");
  // Drawn only once it scrolls into view: a long list of products doesn't draw hundreds of
  // models at once (each one is a small 3D render).
  const box = useRef<HTMLSpanElement>(null);
  const [seen, setSeen] = useState(false);
  useEffect(() => {
    const el = box.current;
    if (!el || seen) return;
    if (typeof IntersectionObserver === "undefined") { setSeen(true); return; }
    const io = new IntersectionObserver((es) => { if (es.some((e) => e.isIntersecting)) { setSeen(true); io.disconnect(); } }, { rootMargin: "200px" });
    io.observe(el);
    return () => io.disconnect();
  }, [seen]);
  useEffect(() => {
    if (!seen) return;
    let alive = true;
    modelThumb(config).then((u) => alive && setSrc(u));
    return () => { alive = false; };
  }, [seen, JSON.stringify(config)]); // eslint-disable-line react-hooks/exhaustive-deps
  return (
    <span ref={box} className={`model-thumb ${className}`}>
      {src ? <img src={src} alt="" draggable={false} /> : <span className="small muted">Drawing…</span>}
      <span className="model-tag">{label}</span>
    </span>
  );
}
