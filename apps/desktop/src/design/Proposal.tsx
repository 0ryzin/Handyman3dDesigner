import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { api, Basket, BasketItem, BusinessProfile, dateText, DesignView, errorText, ItemView, money, Project, roomLabel, RoomView } from "../api";
import { Logo } from "../components/Logo";
import { Modal } from "../components/Modal";
import { labourVat } from "../components/QuoteView";
import { spansAgainstWalls } from "./PanelPlacer";
import { modelThumb } from "./thumbnails";
import { mmText } from "./units";
import { RenderView } from "./Viewport3D";

type Render = (w: number, h: number, samples: number, onProgress: (f: number) => void, cancelled: () => boolean, view: RenderView) => Promise<string | null>;

// Pictures from inside the room, as the customer will see it. The plan is drawn to scale
// separately (not a picture from above); an overview from above can still be added.
const VIEWS: [RenderView, string][] = [
  ["eye", "The room at eye level"],
  ["doorway", "From the doorway"],
  ["eye2", "From the other corner"],
  ["eye3", "From a third corner"],
  ["eye4", "From the fourth corner"],
  ["overview", "Overview from above (optional)"],
];

type Pt = [number, number];

/** Where a placed product sits, in words: which wall, and how far from the left-hand corner as seen
 * from inside the room (the same way round as the wall elevations). */
function inPoly(p: Pt, poly: number[][]) {
  let c = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const [xi, yi] = poly[i], [xj, yj] = poly[j];
    if (yi > p[1] !== yj > p[1] && p[0] < ((xj - xi) * (p[1] - yi)) / (yj - yi) + xi) c = !c;
  }
  return c;
}

/** The product another one is set into or stands on (a hob in a base unit, a basin on a vanity). */
function hostOf(it: ItemView, items: ItemView[]): ItemView | undefined {
  const e = (x: ItemView) => x.config.elevationMm || 0;
  const under = (o: ItemView) => e(o) < e(it) || (e(o) === e(it) && o.config.widthMm * o.depthMm > it.config.widthMm * it.depthMm);
  return items.find((o) => o.id !== it.id && under(o) && e(o) < 1000 && inPoly([it.xMm, it.yMm], o.corners));
}

export function positionText(room: RoomView, it: ItemView, items: ItemView[] = []): string {
  const s = spansAgainstWalls(room, it);
  const host = hostOf(it, items);
  if (!s.length && host) return `In or on ${host.id}`;
  if (!s.length) return "Free-standing in the room";
  return s.map(([wi, a, b]) => {
    const w = room.walls[wi];
    const L = w.lengthMm;
    const u = [(w.end[0] - w.start[0]) / (L || 1), (w.end[1] - w.start[1]) / (L || 1)];
    const flip = u[0] * w.outward[1] - u[1] * w.outward[0] < 0;
    const left = flip ? L - b : a;
    return `Wall ${w.label}, ${mmText(left)} from the left`;
  }).join("; ");
}

/**
 * The floor plan, to scale, seen straight down: the walls at their real thickness with their inside
 * lengths dimensioned, doors (with the way they open) and windows in the walls, and every product's
 * footprint numbered to match the schedule. A drawing, not a picture of the 3D room.
 */
export function PlanSvg({ room, items }: { room: RoomView; items: ItemView[] }) {
  const n = room.corners.length;
  // Outside corners: each inside corner pushed out by the two walls meeting there (mitred).
  const outer: Pt[] = room.corners.map((c, i) => {
    const w1 = room.walls[(i - 1 + n) % n], w2 = room.walls[i];
    const t1 = w1?.thicknessMm || 100, t2 = w2?.thicknessMm || 100;
    const o1 = w1?.outward ?? [0, 0], o2 = w2?.outward ?? [0, 0];
    const dot = o1[0] * o2[0] + o1[1] * o2[1];
    const k = 1 / Math.max(0.2, 1 + dot);
    const t = (t1 + t2) / 2;
    return [c[0] + (o1[0] + o2[0]) * t * k, c[1] + (o1[1] + o2[1]) * t * k];
  });
  const all = [...room.corners, ...outer];
  const xs = all.map((c) => c[0]), ys = all.map((c) => c[1]);
  const pad = 900;
  const [x0, x1, y0, y1] = [Math.min(...xs) - pad, Math.max(...xs) + pad, Math.min(...ys) - pad, Math.max(...ys) + pad + 500];
  // Plan y runs up; the drawing's y runs down.
  const X = (p: Pt) => p[0];
  const Y = (p: Pt) => y1 - (p[1] - y0);
  const P = (p: Pt) => `${X(p)},${Y(p)}`;
  const big = Math.max(x1 - x0, y1 - y0);
  const fDim = big / 55, fItem = big / 70;
  const along = (w: RoomView["walls"][number], d: number, out = 0): Pt => {
    const L = w.lengthMm || 1;
    return [w.start[0] + ((w.end[0] - w.start[0]) / L) * d + w.outward[0] * out, w.start[1] + ((w.end[1] - w.start[1]) / L) * d + w.outward[1] * out];
  };
  const wallPath = `M ${outer.map(P).join(" L ")} Z M ${room.corners.map(P).join(" L ")} Z`;
  return (
    <svg viewBox={`${x0} ${y0} ${x1 - x0} ${y1 - y0}`} className="pp-plan" role="img" aria-label="Floor plan to scale">
      <polygon points={room.corners.map(P).join(" ")} fill="#FBFAF7" />
      <path d={wallPath} fill="#2B3446" fillRule="evenodd" stroke="#070C17" strokeWidth={8} />
      {room.openings.filter((o) => o.span).map((o) => {
        const w = room.walls[o.wall];
        const t = w.thicknessMm || 100;
        const [a, b] = o.span as [number, number];
        const door = o.kind === "door" || o.kind === "doubleDoor" || o.kind === "opening";
        const hole = [along(w, a, -4), along(w, b, -4), along(w, b, t + 4), along(w, a, t + 4)];
        const parts = [<polygon key="h" points={hole.map(P).join(" ")} fill="#FFFFFF" stroke="#070C17" strokeWidth={8} />];
        if (!door) {
          // A window: the frame line and the glass line along the wall.
          parts.push(<line key="g1" x1={X(along(w, a, t * 0.4))} y1={Y(along(w, a, t * 0.4))} x2={X(along(w, b, t * 0.4))} y2={Y(along(w, b, t * 0.4))} stroke="#6B8FB5" strokeWidth={14} />);
          parts.push(<line key="g2" x1={X(along(w, a, t * 0.6))} y1={Y(along(w, a, t * 0.6))} x2={X(along(w, b, t * 0.6))} y2={Y(along(w, b, t * 0.6))} stroke="#6B8FB5" strokeWidth={14} />);
        } else if (o.kind !== "opening") {
          // Door leaves drawn open at 90° with the arc they sweep. Left and right are as seen from
          // inside the room, where the wall's far end is on the left.
          const side = o.swing === "out" ? 1 : -1;
          const base = o.swing === "out" ? t : 0;
          const leaves: [number, number][] = o.kind === "doubleDoor" ? [[a, (a + b) / 2], [b, (a + b) / 2]] : [o.hinge === "left" ? [b, a] : [a, b]];
          leaves.forEach(([h, e], k) => {
            const r = Math.abs(e - h);
            const H = along(w, h, base), E = along(w, e, base), O = along(w, h, base + side * r);
            // The short way round from the open leaf to the closed position (screen y runs down,
            // so a positive cross product is clockwise: SVG's sweep flag 1).
            const cross = (X(O) - X(H)) * (Y(E) - Y(H)) - (Y(O) - Y(H)) * (X(E) - X(H));
            const sweep = cross > 0 ? 1 : 0;
            parts.push(<line key={`l${k}`} x1={X(H)} y1={Y(H)} x2={X(O)} y2={Y(O)} stroke="#070C17" strokeWidth={14} />);
            parts.push(<path key={`a${k}`} d={`M ${P(O)} A ${r} ${r} 0 0 ${sweep} ${P(E)}`} fill="none" stroke="#070C17" strokeWidth={8} strokeDasharray="30 22" />);
          });
        }
        return <g key={o.label}>{parts}</g>;
      })}
      {[...items].sort((a, b) => (a.config.elevationMm || 0) - (b.config.elevationMm || 0)).map((it) => {
        // Wall cupboards and other things up the wall: dashed, labelled near the wall so they
        // don't hide what stands on the floor under them.
        const high = (it.config.elevationMm || 0) >= 1000;
        const r = (it.rotationDeg * Math.PI) / 180;
        const f = [Math.sin(r), -Math.cos(r)];
        // Hobs and sinks sit in the unit under them: their labels go towards the front instead.
        const inset = ["hob", "sink", "tap"].includes(it.config.kind) || (!high && !!hostOf(it, items));
        const back = high ? it.depthMm / 2 - fItem * 0.9 : inset ? -(it.depthMm / 2 + fItem * 0.2) : 0;
        const l: Pt = [it.xMm - f[0] * back, it.yMm - f[1] * back];
        return (
          <g key={it.id}>
            <polygon points={it.corners.map((c) => P(c as Pt)).join(" ")} fill={high ? "none" : "#568F72"} fillOpacity={0.18} stroke="#3D6B54" strokeWidth={12} strokeDasharray={high ? "40 30" : undefined} />
            <text x={X(l)} y={Y(l)} fontSize={high ? fItem * 0.85 : fItem} textAnchor="middle" dominantBaseline="middle" fill={high ? "#3D6B54" : "#070C17"} fontWeight={600}>{it.id}</text>
          </g>
        );
      })}
      {room.walls.map((w) => {
        // Dimension line outside the wall: the inside length, with end ticks.
        const off = (w.thicknessMm || 100) + 330;
        const A = along(w, 0, off), B = along(w, w.lengthMm, off);
        const tick = (p: Pt, q: Pt) => <line x1={X(p)} y1={Y(p)} x2={X(q)} y2={Y(q)} stroke="#555" strokeWidth={8} />;
        const M = along(w, w.lengthMm / 2, off + fDim * 0.75);
        const vertical = Math.abs(w.outward[0]) > Math.abs(w.outward[1]);
        return (
          <g key={w.index}>
            <line x1={X(A)} y1={Y(A)} x2={X(B)} y2={Y(B)} stroke="#555" strokeWidth={8} />
            {tick(along(w, 0, off - 110), along(w, 0, off + 110))}
            {tick(along(w, w.lengthMm, off - 110), along(w, w.lengthMm, off + 110))}
            {tick(along(w, 0, (w.thicknessMm || 100) + 40), along(w, 0, off - 110))}
            {tick(along(w, w.lengthMm, (w.thicknessMm || 100) + 40), along(w, w.lengthMm, off - 110))}
            <text x={X(M)} y={Y(M)} fontSize={fDim} textAnchor="middle" dominantBaseline="middle" fill="#222"
              transform={vertical ? `rotate(${w.outward[0] > 0 ? 90 : -90} ${X(M)} ${Y(M)})` : undefined}>Wall {w.label}: {mmText(w.lengthMm)}</text>
          </g>
        );
      })}
      {/* Scale bar: one metre. */}
      <g>
        <rect x={x0 + 300} y={y1 - 420} width={1000} height={70} fill="#070C17" />
        <rect x={x0 + 800} y={y1 - 420} width={500} height={70} fill="#FFFFFF" stroke="#070C17" strokeWidth={8} />
        <text x={x0 + 300} y={y1 - 230} fontSize={fDim * 0.8} fill="#222">0</text>
        <text x={x0 + 1300} y={y1 - 230} fontSize={fDim * 0.8} fill="#222" textAnchor="end">1 m</text>
        <text x={x0 + 1500} y={y1 - 340} fontSize={fDim * 0.9} fill="#222" fontWeight={600}>Floor area {room.areaM2.toFixed(2)} m² · perimeter {(room.perimeterMm / 1000).toFixed(2)} m</text>
      </g>
    </svg>
  );
}

/** One wall seen from inside the room: its doors and windows and the products against it. */
function ElevationSvg({ room, wall, items }: { room: RoomView; wall: number; items: ItemView[] }) {
  const w = room.walls[wall];
  const H = room.ceilingMm;
  const L = w.lengthMm;
  // Seen from inside, facing the wall: the right hand points along (outward.y, -outward.x).
  // When the wall runs the other way, distances along it are flipped so the drawing matches what you see.
  const u = [(w.end[0] - w.start[0]) / (L || 1), (w.end[1] - w.start[1]) / (L || 1)];
  const flip = u[0] * w.outward[1] - u[1] * w.outward[0] < 0;
  const X = (a: number, b: number): [number, number] => (flip ? [L - b, L - a] : [a, b]);
  const against = items.flatMap((it) => spansAgainstWalls(room, it).filter((s) => s[0] === wall).map((s) => ({ it, a: s[1], b: s[2] })));
  const pad = 200;
  return (
    <svg viewBox={`${-pad} ${-pad} ${L + 2 * pad} ${H + 2 * pad}`} className="pp-elev" role="img" aria-label={`Wall ${w.label}`}>
      <rect x={0} y={0} width={L} height={H} fill="#FBFAF7" stroke="#070C17" strokeWidth={20} />
      {room.openings.filter((o) => o.wall === wall && o.span).map((o) => {
        const [a, b] = X(...(o.span as [number, number]));
        return <rect key={o.label} x={a} y={H - o.sillMm - o.heightMm} width={b - a} height={o.heightMm} fill="#DCE9F5" stroke="#6B8FB5" strokeWidth={12} />;
      })}
      {against.map(({ it, a: a0, b: b0 }) => {
        const [a, b] = X(a0, b0);
        const bottom = it.config.elevationMm || 0;
        const top = bottom + it.config.heightMm + (it.config.worktop && it.config.kind !== "worktop" ? Number(it.config.options?.worktopT ?? 38) : 0);
        return (
          <g key={it.id}>
            <rect x={a} y={H - top} width={b - a} height={top - bottom} fill="#568F72" fillOpacity={0.2} stroke="#3D6B54" strokeWidth={10} />
            <text x={(a + b) / 2} y={H - (top + bottom) / 2} fontSize={90} textAnchor="middle" dominantBaseline="middle" fill="#070C17">{it.id}</text>
          </g>
        );
      })}
      <text x={L / 2} y={H + 140} fontSize={100} textAnchor="middle" fill="#333">Wall {w.label} · {mmText(L)} long · {mmText(H)} high</text>
    </svg>
  );
}

function lineGroups(items: BasketItem[]) {
  const m = new Map<string, BasketItem[]>();
  for (const i of items) {
    const k = i.kind === "labour" ? "Labour" : i.category || "Other items";
    m.set(k, [...(m.get(k) ?? []), i]);
  }
  return [...m.entries()].sort((a, b) => (a[0] === "Labour" ? 1 : b[0] === "Labour" ? -1 : a[0].localeCompare(b[0])));
}

/**
 * The customer proposal: the business's details, the customer and room, several rendered views,
 * the floor plan and wall elevations, the room's measurements, the itemised products (with a
 * picture of each product's model, retailer, code, quantity and prices), materials and labour
 * separately, the totals and the notes. Printed, or saved as a PDF from the print window.
 */
export function ProposalDialog({ project, view, render, onClose }: { project: Project; view: DesignView; render: Render; onClose: () => void }) {
  const [chosen, setChosen] = useState<RenderView[]>(["eye", "doorway", "eye2", "eye3", "eye4"]);
  const [stage, setStage] = useState<"choose" | "making" | "ready">("choose");
  const [progress, setProgress] = useState<{ step: string; f: number }>({ step: "", f: 0 });
  const [doc, setDoc] = useState<{ renders: { label: string; url: string }[]; basket: Basket; business: BusinessProfile; pics: Map<string, string>; photos: Map<number, { src: string; credit: string }> } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const cancel = useRef(false);
  const room = view.room as RoomView;

  async function make() {
    cancel.current = false;
    setStage("making");
    setError(null);
    try {
      const renders: { label: string; url: string }[] = [];
      for (const [i, v] of chosen.entries()) {
        const label = VIEWS.find((x) => x[0] === v)?.[1] ?? v;
        setProgress({ step: `Rendering ${label.toLowerCase()} (${i + 1} of ${chosen.length})`, f: 0 });
        const url = await render(1920, 1080, 12, (f) => setProgress({ step: `Rendering ${label.toLowerCase()} (${i + 1} of ${chosen.length})`, f }), () => cancel.current, v);
        if (cancel.current) { setStage("choose"); return; }
        if (url) renders.push({ label, url });
      }
      setProgress({ step: "Gathering prices and product pictures", f: 1 });
      const [basket, business] = await Promise.all([api.getBasket(project.id), api.businessGet()]);
      // A picture of each product placed in the room (its generated model).
      const pics = new Map<string, string>();
      for (const it of view.items) {
        const key = it.config.source?.code || it.name;
        if (!pics.has(key)) {
          try { pics.set(key, await modelThumb(it.config)); } catch { /* no picture */ }
        }
      }
      // Product photos for the schedule: your own photo of the product first; otherwise the
      // retailer's picture (shown from its website, as in the Shop) where pictures are allowed for
      // that retailer; otherwise the picture of the product's model, marked as such.
      const photos = new Map<number, { src: string; credit: string }>();
      try {
        const [lib, retailers] = await Promise.all([api.productLibrary(), api.listRetailers()]);
        const allowed = (r: string) => retailers.find((s) => s.name === r)?.showPictures ?? true;
        for (const i of basket.items) {
          if (i.imageFile) {
            const url = await api.productImage(i.imageFile).catch(() => "");
            if (url) { photos.set(i.id, { src: url, credit: "Your photo" }); continue; }
          }
          const p = lib.find((x) => (i.productId != null && x.catalogueId === i.productId) || (x.code && x.code === i.code && x.retailer === i.retailer));
          if (p?.imageUrl && allowed(i.retailer)) photos.set(i.id, { src: p.imageUrl, credit: `Picture: ${i.retailer}` });
        }
      } catch { /* model pictures are used */ }
      setDoc({ renders, basket, business, pics, photos });
      setStage("ready");
    } catch (e) {
      setError(errorText(e));
      setStage("choose");
    }
  }

  useEffect(() => () => { cancel.current = true; }, []);
  // While the proposal is open, printing prints the proposal (a copy kept outside the dialog,
  // so its pages aren't cut off by the dialog's scrolling).
  useEffect(() => {
    if (stage !== "ready") return;
    document.body.classList.add("printing-proposal");
    return () => document.body.classList.remove("printing-proposal");
  }, [stage]);

  if (stage !== "ready" || !doc) {
    return (
      <Modal title="Customer proposal" onClose={() => { cancel.current = true; onClose(); }} wide>
        <div className="form">
          <p className="small">A proposal to give the customer: your business details (from Your business), the customer and room, pictures of the room, the plan, wall elevations, measurements, every product with its price, labour and the total. Pictures are rendered at Full HD; it takes about a minute per picture.</p>
          <fieldset className="pp-views">
            <legend>Pictures to include</legend>
            {VIEWS.map(([v, t]) => (
              <label key={v} className="check"><input type="checkbox" checked={chosen.includes(v)} disabled={stage === "making"}
                onChange={(e) => setChosen(e.target.checked ? [...chosen, v] : chosen.filter((x) => x !== v))} /> {t}</label>
            ))}
          </fieldset>
          {stage === "making" ? (
            <div className="render-progress">
              <span className="small">{progress.step}</span>
              <progress value={progress.f} max={1} />
              <button className="btn sm" onClick={() => { cancel.current = true; }}>Cancel</button>
            </div>
          ) : (
            <div><button className="btn primary" onClick={make}>Make the proposal</button></div>
          )}
          {error && <p className="problem">{error}</p>}
        </div>
      </Modal>
    );
  }

  const { basket, business, renders, pics, photos } = doc;
  const rate = labourVat(project.id);
  const vat = rate > 0 ? Math.round(basket.labourPence * rate / 100) : 0;
  const total = basket.totalPence + vat;
  const today = new Date().toISOString().slice(0, 10);
  const wallsWithThings = room.walls.filter((w) => room.openings.some((o) => o.wall === w.index) || view.items.some((it) => spansAgainstWalls(room, it).some((s) => s[0] === w.index)));
  const picFor = (i: BasketItem): { src: string; credit: string } | undefined => {
    const own = photos.get(i.id);
    if (own) return own;
    const placed = view.items.find((it) => (it.config.source?.code && it.config.source.code === i.code) || (it.config.source?.name && it.config.source.name === i.name));
    const model = placed ? pics.get(placed.config.source?.code || placed.name) : undefined;
    return model ? { src: model, credit: "Model" } : undefined;
  };
  const body = (
      <>
        <section className="pp-page pp-cover">
          <header className="pp-biz">
            {business.logo && <img src={business.logo} alt="" className="pp-logo" />}
            <div>
              <h1>{business.tradingName || "Your business name (enter it in Your business)"}</h1>
              <p className="small">{[business.address, business.phone, business.email, business.website].filter(Boolean).join(" · ")}</p>
            </div>
          </header>
          <h2>Proposal: {project.name}</h2>
          <p>For <strong>{project.customerName}</strong>{project.customerAddress ? `, ${project.customerAddress}` : ""} · {roomLabel(project.roomType)} · {dateText(today)}</p>
          {renders[0] && <img src={renders[0].url} alt={renders[0].label} className="pp-hero" />}
          <p className="pp-total">Total for this room: <strong>{money(total)}</strong></p>
        </section>
        {renders.length > 1 && (
          <section className="pp-page">
            <h2>The finished room</h2>
            <div className="pp-grid">
              {renders.slice(1).map((r) => <figure key={r.label}><img src={r.url} alt={r.label} /><figcaption>{r.label}</figcaption></figure>)}
            </div>
            <p className="small muted">Pictures are drawn from the design; colours and finishes are as close as a picture allows, so compare with samples.</p>
          </section>
        )}
        <section className="pp-page">
          <h2>Plan and measurements</h2>
          <PlanSvg room={room} items={view.items} />
          <p className="small muted">Drawn to scale, seen from straight above. Walls are dark, with their inside lengths; doors are drawn open with the way they swing; windows are the blue lines. Shaded: on the floor. Dashed: on the wall above (wall cupboards and similar). Positions are measured from the left-hand corner of each wall as you face it.</p>
          <table className="q-table pp-meas">
            <tbody>
              <tr><td>Floor area</td><td>{room.areaM2.toFixed(2)} m²</td><td>Ceiling height</td><td>{mmText(room.ceilingMm)}</td></tr>
              <tr><td>Walls</td><td colSpan={3}>{room.walls.map((w) => `${w.label} ${mmText(w.lengthMm)}`).join(" · ")}</td></tr>
              {room.openings.length > 0 && <tr><td>Doors and windows</td><td colSpan={3}>{room.openings.map((o) => `${o.name} ${mmText(o.widthMm)} × ${mmText(o.heightMm)}`).join(" · ")}</td></tr>}
            </tbody>
          </table>
          {view.items.length > 0 && (
            <table className="q-table pp-sched">
              <thead><tr><th>No.</th><th>Product</th><th>Size (W × D × H)</th><th>Position</th></tr></thead>
              <tbody>
                {view.items.map((it) => (
                  <tr key={it.id}>
                    <td><strong>{it.id}</strong></td>
                    <td>{it.config.source?.name ?? it.name}</td>
                    <td>{mmText(it.config.widthMm)} × {mmText(it.depthMm)} × {mmText(it.config.heightMm)}</td>
                    <td>{positionText(room, it, view.items)}{(it.config.elevationMm || 0) > 0 ? `, ${mmText(it.config.elevationMm || 0)} off the floor` : ""}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </section>
        {wallsWithThings.length > 0 && (
          <section className="pp-page">
            <h2>Wall elevations</h2>
            <div className="pp-elevs">
              {wallsWithThings.map((w) => <ElevationSvg key={w.index} room={room} wall={w.index} items={view.items} />)}
            </div>
          </section>
        )}
        <section className="pp-page">
          <h2>Products, materials and labour</h2>
          {lineGroups(basket.items).map(([cat, items]) => (
            <table key={cat} className="q-table pp-lines">
              <thead><tr><th colSpan={2}>{cat}</th><th>Supplier</th><th>Code</th><th className="num">Qty</th><th className="num">Each</th><th className="num">Total</th></tr></thead>
              <tbody>
                {items.map((i) => {
                  const pic = picFor(i);
                  return (
                    <tr key={i.id}>
                      <td className="pp-pic">{pic ? <><img src={pic.src} alt="" referrerPolicy="no-referrer" /><span className="pp-credit">{pic.credit}</span></> : null}</td>
                      <td>{i.name}{i.widthMm > 0 && <div className="muted small">{i.widthMm} × {i.depthMm} × {i.heightMm} mm</div>}</td>
                      <td>{i.retailer || "—"}</td>
                      <td>{i.code || "—"}</td>
                      <td className="num">{i.quantity}</td>
                      <td className="num">{i.unitPricePence ? money(i.unitPricePence) : "price to confirm"}</td>
                      <td className="num">{i.lineTotalPence ? money(i.lineTotalPence) : "—"}</td>
                    </tr>
                  );
                })}
              </tbody>
              <tfoot><tr><td colSpan={6}>Subtotal: {cat}</td><td className="num">{money(items.reduce((a, i) => a + i.lineTotalPence, 0))}</td></tr></tfoot>
            </table>
          ))}
          <table className="q-sum">
            <tbody>
              <tr><td>Products and materials</td><td className="num">{money(basket.materialsPence)}</td></tr>
              <tr><td>Labour</td><td className="num">{money(basket.labourPence)}</td></tr>
              {vat > 0 && <tr><td>VAT on labour at {rate}%</td><td className="num">{money(vat)}</td></tr>}
              <tr className="q-grand"><td>Total</td><td className="num">{money(total)}</td></tr>
            </tbody>
          </table>
          <h3>Notes and assumptions</h3>
          <ul className="small">
            <li>Product prices are the retailers' own prices on the dates they were checked, as the retailers show them (UK retail prices normally include VAT). Prices change: they are confirmed when ordering.</li>
            {rate > 0 ? <li>VAT at {rate}% is added to labour.</li> : <li>No VAT is added to labour.</li>}
            {basket.unpricedLines > 0 && <li>{basket.unpricedLines} item{basket.unpricedLines === 1 ? " has" : "s have"} no price yet and {basket.unpricedLines === 1 ? "is" : "are"} not in the total.</li>}
            {basket.unconfirmedPence > 0 && <li>{money(basket.unconfirmedPence)} of the prices are still to be confirmed with the retailer.</li>}
            <li>Measurements are those taken for this room; product pictures are your own photos or the retailers' pictures (credited), or, where there is none, a picture of the product's model (marked "Model").</li>
          </ul>
          {business.notes && <p className="small pp-terms">{business.notes}</p>}
        </section>
        <footer className="pp-foot small muted">{[business.tradingName, business.phone].filter(Boolean).join(" · ")}{(business.tradingName || business.phone) ? " · " : ""}<span className="pp-made"><Logo size={13} /> Prepared with Handyman 3D Designer</span></footer>
      </>
  );
  return (
    <Modal title="Customer proposal" onClose={onClose} huge>
      <div className="q-tools no-print">
        <span className="small muted">Check it, then print it or choose "Save as PDF" (Microsoft Print to PDF) in the print window.</span>
        <button className="btn primary" onClick={() => window.print()}>Print or save as PDF</button>
      </div>
      {createPortal(<div id="proposal-print" className="proposal">{body}</div>, document.body)}
      <div className="proposal proposal-preview">{body}</div>
    </Modal>
  );
}
