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

const VIEWS: [RenderView, string][] = [
  ["eye", "The room at eye level"],
  ["eye2", "From the other corner"],
  ["overview", "Overview"],
  ["plan", "From above"],
];

/** The floor plan: walls with their lengths, doors and windows, and each product's footprint. */
function PlanSvg({ room, items }: { room: RoomView; items: ItemView[] }) {
  const xs = room.corners.map((c) => c[0]), ys = room.corners.map((c) => c[1]);
  const pad = 450;
  const [x0, x1, y0, y1] = [Math.min(...xs) - pad, Math.max(...xs) + pad, Math.min(...ys) - pad, Math.max(...ys) + pad];
  // Plan y runs up; the drawing's y runs down.
  const P = (p: [number, number]) => `${p[0]},${y1 - (p[1] - y0)}`;
  const big = Math.max(x1 - x0, y1 - y0);
  const fWall = big / 48, fItem = big / 75;
  return (
    <svg viewBox={`${x0} ${y0} ${x1 - x0} ${y1 - y0}`} className="pp-plan" role="img" aria-label="Floor plan">
      <polygon points={room.corners.map((c) => P(c)).join(" ")} fill="#F7F6F2" stroke="#070C17" strokeWidth={60} strokeLinejoin="miter" />
      {room.openings.filter((o) => o.span).map((o) => {
        const w = room.walls[o.wall];
        const len = w.lengthMm || 1;
        const u = [(w.end[0] - w.start[0]) / len, (w.end[1] - w.start[1]) / len];
        const [a, b] = o.span as [number, number];
        const pa: [number, number] = [w.start[0] + u[0] * a, w.start[1] + u[1] * a];
        const pb: [number, number] = [w.start[0] + u[0] * b, w.start[1] + u[1] * b];
        const door = o.kind === "door" || o.kind === "doubleDoor" || o.kind === "opening";
        return <line key={o.label} x1={P(pa).split(",")[0]} y1={P(pa).split(",")[1]} x2={P(pb).split(",")[0]} y2={P(pb).split(",")[1]} stroke={door ? "#FFFFFF" : "#8FB3D9"} strokeWidth={door ? 70 : 50} />;
      })}
      {[...items].sort((a, b) => (a.config.elevationMm || 0) - (b.config.elevationMm || 0)).map((it) => {
        // Wall cupboards and other things up the wall: dashed, labelled near the wall so they
        // don't hide what stands on the floor under them.
        const high = (it.config.elevationMm || 0) >= 1000;
        const r = (it.rotationDeg * Math.PI) / 180;
        const f = [Math.sin(r), -Math.cos(r)];
        // Hobs and sinks sit in the unit under them: their labels go towards the front instead.
        const inset = ["hob", "sink", "tap"].includes(it.config.kind);
        const back = high ? it.depthMm / 2 - fItem * 0.9 : inset ? -(it.depthMm / 2 + fItem * 0.2) : 0;
        const [lx, ly] = P([it.xMm - f[0] * back, it.yMm - f[1] * back]).split(",").map(Number);
        return (
          <g key={it.id}>
            <polygon points={it.corners.map((c) => P(c)).join(" ")} fill={high ? "none" : "#568F72"} fillOpacity={0.18} stroke="#568F72" strokeWidth={14} strokeDasharray={high ? "40 30" : undefined} />
            <text x={lx} y={ly} fontSize={high ? fItem * 0.85 : fItem} textAnchor="middle" dominantBaseline="middle" fill={high ? "#3D6B54" : "#070C17"}>{it.id}</text>
          </g>
        );
      })}
      {room.walls.map((w) => {
        const mx = (w.start[0] + w.end[0]) / 2 + w.outward[0] * 300, my = (w.start[1] + w.end[1]) / 2 + w.outward[1] * 300;
        const vertical = Math.abs(w.outward[0]) > Math.abs(w.outward[1]);
        const q = P([mx, my]).split(",");
        return <text key={w.index} x={Number(q[0])} y={Number(q[1])} fontSize={fWall} textAnchor="middle" dominantBaseline="middle" fill="#333"
          transform={vertical ? `rotate(${w.outward[0] > 0 ? 90 : -90} ${q[0]} ${q[1]})` : undefined}>{w.label}: {mmText(w.lengthMm)}</text>;
      })}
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
  const [chosen, setChosen] = useState<RenderView[]>(["eye", "eye2", "overview", "plan"]);
  const [stage, setStage] = useState<"choose" | "making" | "ready">("choose");
  const [progress, setProgress] = useState<{ step: string; f: number }>({ step: "", f: 0 });
  const [doc, setDoc] = useState<{ renders: { label: string; url: string }[]; basket: Basket; business: BusinessProfile; pics: Map<string, string> } | null>(null);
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
      setDoc({ renders, basket, business, pics });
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

  const { basket, business, renders, pics } = doc;
  const rate = labourVat(project.id);
  const vat = rate > 0 ? Math.round(basket.labourPence * rate / 100) : 0;
  const total = basket.totalPence + vat;
  const today = new Date().toISOString().slice(0, 10);
  const wallsWithThings = room.walls.filter((w) => room.openings.some((o) => o.wall === w.index) || view.items.some((it) => spansAgainstWalls(room, it).some((s) => s[0] === w.index)));
  const picFor = (i: BasketItem) => {
    const placed = view.items.find((it) => (it.config.source?.code && it.config.source.code === i.code) || (it.config.source?.name && it.config.source.name === i.name));
    return placed ? pics.get(placed.config.source?.code || placed.name) : undefined;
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
          <p className="small muted">Shaded: on the floor. Dashed: on the wall above (wall cupboards and similar).</p>
          <table className="q-table pp-meas">
            <tbody>
              <tr><td>Floor area</td><td>{room.areaM2.toFixed(2)} m²</td><td>Ceiling height</td><td>{mmText(room.ceilingMm)}</td></tr>
              <tr><td>Walls</td><td colSpan={3}>{room.walls.map((w) => `${w.label} ${mmText(w.lengthMm)}`).join(" · ")}</td></tr>
              {room.openings.length > 0 && <tr><td>Doors and windows</td><td colSpan={3}>{room.openings.map((o) => `${o.name} ${mmText(o.widthMm)} × ${mmText(o.heightMm)}`).join(" · ")}</td></tr>}
            </tbody>
          </table>
          <p className="small">{view.items.map((it) => `${it.id}: ${it.config.source?.name ?? it.name}`).join(" · ")}</p>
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
                      <td className="pp-pic">{pic ? <img src={pic} alt="" /> : null}</td>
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
            <li>Measurements are those taken for this room; product pictures show the generated models, not the retailers' photographs.</li>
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
