import { ProductConfig } from "../api";
import { KINDS } from "./products";

/**
 * The product library. Clicking a product opens its options (it is never placed by the click);
 * dragging it into the room places it there.
 */
export function ProductLibrary({ defaults, onOpen, onDragStart, onDragEnd }: {
  defaults: ProductConfig[];
  onOpen: (c: ProductConfig) => void;
  onDragStart: (c: ProductConfig) => void;
  onDragEnd: () => void;
}) {
  return (
    <div className="library">
      <p className="muted small">Click a product to choose its size and colour, or drag it straight into the room.</p>
      <h4 className="lib-group">Kitchen</h4>
      <div className="lib-grid">
        {KINDS.map((k) => {
          const base = defaults.find((d) => d.kind === k.kind);
          if (!base) return null;
          return (
            <button key={k.kind} className="lib-card" draggable title={k.blurb}
              onClick={() => onOpen(base)}
              onDragStart={(e) => {
                e.dataTransfer.setData("application/x-h3d-product", k.kind);
                e.dataTransfer.effectAllowed = "copy";
                onDragStart(base);
              }}
              onDragEnd={onDragEnd}>
              <svg viewBox="0 0 100 100" aria-hidden="true"><path d={k.icon} /></svg>
              <strong>{k.name}</strong>
              <span className="muted small">{k.blurb}</span>
            </button>
          );
        })}
      </div>
      <p className="muted small">Bathroom and bedroom products come in a later build.</p>
    </div>
  );
}
