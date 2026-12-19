import { useEffect, useState } from "react";
import { Modal } from "./Modal";

/** Set once the tour has been finished, skipped or turned off, so it isn't offered again. */
export const TOUR_KEY = "h3d.tour.seen";
/** Asks the app to open the tour (from Help & about). */
export const TOUR_EVENT = "h3d:open-tour";

export function tourSeen(): boolean {
  try { return localStorage.getItem(TOUR_KEY) === "1"; } catch { return true; }
}
function markSeen() {
  try { localStorage.setItem(TOUR_KEY, "1"); } catch { /* not kept */ }
}
export function openTour() {
  window.dispatchEvent(new Event(TOUR_EVENT));
}

const NAVY = "#070C17", GREEN = "#568F72", SLATE = "#2B3446", LINE = "#C9D1DB", PAPER = "#F7F6F2";

/** Small drawings for each step: simple shapes in the app's colours, not screenshots. */
function Picture({ step }: { step: number }) {
  const frame = (children: React.ReactNode) => (
    <svg viewBox="0 0 320 170" className="tour-pic" role="img" aria-hidden="true">
      <rect x="1" y="1" width="318" height="168" rx="12" fill={PAPER} stroke={LINE} />
      {children}
    </svg>
  );
  switch (step) {
    case 0: // A project for a customer
      return frame(<>
        <rect x="30" y="30" width="120" height="110" rx="10" fill="#fff" stroke={LINE} />
        <rect x="44" y="44" width="40" height="30" rx="6" fill={GREEN} opacity=".25" />
        <rect x="44" y="84" width="90" height="8" rx="4" fill={SLATE} opacity=".8" />
        <rect x="44" y="100" width="60" height="7" rx="3.5" fill={SLATE} opacity=".35" />
        <rect x="175" y="60" width="115" height="34" rx="17" fill={GREEN} />
        <text x="232" y="82" fontSize="14" textAnchor="middle" fill="#fff" fontWeight="700">+ New project</text>
      </>);
    case 1: // Room outline with measurements
      return frame(<>
        <rect x="70" y="35" width="180" height="100" fill="#fff" stroke={NAVY} strokeWidth="6" />
        <line x1="70" y1="150" x2="250" y2="150" stroke="#777" />
        <text x="160" y="163" fontSize="12" textAnchor="middle" fill="#333">4,200 mm</text>
        <line x1="265" y1="35" x2="265" y2="135" stroke="#777" />
        <text x="282" y="90" fontSize="12" textAnchor="middle" fill="#333" transform="rotate(90 282 90)">3,200 mm</text>
        <rect x="100" y="132" width="40" height="7" fill="#fff" />
      </>);
    case 2: // 2D and 3D
      return frame(<>
        <rect x="25" y="40" width="110" height="80" fill="#fff" stroke={NAVY} strokeWidth="4" />
        <rect x="35" y="48" width="40" height="22" fill={GREEN} opacity=".3" stroke={GREEN} />
        <text x="80" y="140" fontSize="13" textAnchor="middle" fill="#333">Plan</text>
        <path d="M150 80 l20 0 m-6 -6 l6 6 l-6 6" stroke="#777" strokeWidth="2" fill="none" />
        <polygon points="190,100 250,70 300,95 240,128" fill="#E9E4DA" stroke={SLATE} />
        <polygon points="190,100 190,45 250,18 250,70" fill="#F1EDE6" stroke={SLATE} />
        <polygon points="250,70 250,18 300,42 300,95" fill="#E6E1D8" stroke={SLATE} />
        <text x="245" y="150" fontSize="13" textAnchor="middle" fill="#333">3D</text>
      </>);
    case 3: // Finding products
      return frame(<>
        <rect x="25" y="25" width="270" height="26" rx="13" fill="#fff" stroke={LINE} />
        <text x="42" y="43" fontSize="12" fill="#888">Search names, codes, colours</text>
        {["Kitchen", "Bathroom", "Lighting"].map((t, i) => <g key={t}><rect x={25 + i * 92} y="62" width="84" height="22" rx="11" fill={i === 1 ? GREEN : "#fff"} stroke={LINE} /><text x={67 + i * 92} y="77" fontSize="11" textAnchor="middle" fill={i === 1 ? "#fff" : "#333"}>{t}</text></g>)}
        {[0, 1, 2].map((i) => <rect key={i} x={25 + i * 92} y="94" width="84" height="56" rx="8" fill="#fff" stroke={LINE} />)}
      </>);
    case 4: // Placing and moving
      return frame(<>
        <rect x="40" y="30" width="240" height="110" fill="#fff" stroke={NAVY} strokeWidth="4" />
        <rect x="48" y="38" width="60" height="40" fill={GREEN} opacity=".25" stroke={GREEN} />
        <rect x="150" y="38" width="60" height="40" fill={GREEN} opacity=".5" stroke={GREEN} strokeWidth="2" strokeDasharray="5 4" />
        <path d="M120 58 l22 0 m-6 -6 l6 6 l-6 6" stroke={NAVY} strokeWidth="2" fill="none" />
        <text x="160" y="118" fontSize="12" textAnchor="middle" fill="#333">Drag to move · snaps to walls and units</text>
      </>);
    case 5: // Finishes
      return frame(<>
        {["#D9CBB3", "#8C6A4F", "#E8E8E4", "#5E6266", "#A6B8A9", "#F3F3F0"].map((c, i) => <rect key={c} x={30 + (i % 3) * 90} y={30 + Math.floor(i / 3) * 60} width="80" height="50" rx="8" fill={c} stroke={i === 1 ? GREEN : LINE} strokeWidth={i === 1 ? 3 : 1} />)}
      </>);
    case 6: // Smart tools
      return frame(<>
        <rect x="25" y="30" width="80" height="110" rx="6" fill="#fff" stroke={LINE} />
        <rect x="31" y="36" width="68" height="60" fill={GREEN} opacity=".5" /><rect x="31" y="100" width="68" height="34" fill="#E6E9EE" />
        <text x="65" y="158" fontSize="11" textAnchor="middle" fill="#333">Smart Cut</text>
        <rect x="120" y="30" width="80" height="110" rx="6" fill="#fff" stroke={LINE} />
        <rect x="128" y="36" width="30" height="98" fill="#D9D3C7" /><rect x="162" y="36" width="30" height="98" fill="#D9D3C7" /><rect x="157" y="36" width="6" height="98" fill="#9AA3AE" />
        <text x="160" y="158" fontSize="11" textAnchor="middle" fill="#333">Smart Fit</text>
        <rect x="215" y="30" width="80" height="110" rx="6" fill="#fff" stroke={LINE} />
        <rect x="233" y="62" width="44" height="56" rx="4" fill="#A6B8A9" stroke={SLATE} strokeWidth="2" />
        <rect x="229" y="56" width="52" height="9" rx="3" fill={SLATE} />
        <path d="M238 56 q17 -22 34 0" stroke={SLATE} strokeWidth="2" fill="none" />
        <text x="255" y="96" fontSize="11" textAnchor="middle" fill={NAVY} fontWeight="700">5 L</text>
        <text x="255" y="158" fontSize="11" textAnchor="middle" fill="#333">Smart Paint</text>
      </>);
    case 7: // A selected wall
      return frame(<>
        <rect x="40" y="30" width="240" height="110" fill="#fff" stroke={LINE} />
        <rect x="40" y="30" width="240" height="8" fill={GREEN} />
        <rect x="70" y="60" width="50" height="80" fill="#E9E4DA" stroke={SLATE} />
        <rect x="170" y="55" width="70" height="45" fill="#DCEBE6" stroke={SLATE} />
        <text x="160" y="24" fontSize="12" textAnchor="middle" fill={NAVY} fontWeight="700">Wall B selected</text>
      </>);
    case 8: // Final render
      return frame(<>
        <rect x="60" y="22" width="200" height="126" rx="6" fill="#2A3346" />
        <path d="M60 120 L140 80 L260 105 L260 148 L60 148 Z" fill="#E9E4DA" />
        <rect x="160" y="60" width="60" height="45" fill="#A6B8A9" />
        <circle cx="110" cy="40" r="6" fill="#FFF3C8" /><circle cx="210" cy="40" r="6" fill="#FFF3C8" />
        <text x="160" y="164" fontSize="11" textAnchor="middle" fill="#333">4K picture with lights and reflections</text>
      </>);
    default: // Proposal
      return frame(<>
        <rect x="95" y="18" width="130" height="140" rx="6" fill="#fff" stroke={LINE} />
        <rect x="107" y="30" width="106" height="52" fill="#E9E4DA" />
        <rect x="107" y="90" width="80" height="7" rx="3" fill={SLATE} opacity=".8" />
        <rect x="107" y="104" width="106" height="5" rx="2.5" fill={SLATE} opacity=".3" />
        <rect x="107" y="114" width="106" height="5" rx="2.5" fill={SLATE} opacity=".3" />
        <rect x="150" y="132" width="63" height="16" rx="4" fill={GREEN} />
        <text x="181" y="144" fontSize="10" textAnchor="middle" fill="#fff" fontWeight="700">£ Total</text>
      </>);
  }
}

const STEPS: { title: string; text: string; where: string }[] = [
  { title: "Start a project", text: "Every job is a project for a customer. Press New project on the Projects page, pick or add the customer and choose the kind of room.", where: "Projects → New project" },
  { title: "Draw and measure the room", text: "Choose a shape, then type each wall's length as you measured it. Add doors and windows on the wall they're in. Measurements are in millimetres; the plan explains in plain words if two measurements disagree.", where: "Room design → Room" },
  { title: "Plan and 3D", text: "Plan shows the room from above with its measurements; 3D shows it as it will look. They are the same room: a change in one shows in the other, and Undo works in both.", where: "The 3D / Plan switch above the room" },
  { title: "Find products", text: "Add to Room lists real products from B&Q, IKEA, Wickes and Howdens by room and category. Search by name, code or colour, and narrow by retailer. The Shop shows the same products with their details.", where: "Room design → Add to Room, or Shop" },
  { title: "Add and move products", text: "Click a product, then click where it goes: it lines up against the nearest wall and next to other units. Drag it to move it; select it to turn it, change its options or remove it.", where: "In the 3D view or the plan" },
  { title: "Floors, walls and ceilings", text: "Choose finishes for the floor and walls in the Room tab, or select a wall in the 3D view: real flooring, tiles, wall panels and paints. The ceiling has its own card, with real ceiling lights.", where: "Room tab, or select a wall" },
  { title: "Smart Cut, Smart Fit and Smart Paint", text: "Smart Cut works out the panels, planks and tiles to buy and how to cut them. Smart Fit adds the joining profiles and trims wall panels need. Smart Paint works out litres and tins from the retailer's stated coverage. All of them go into the materials list and the basket.", where: "Room → Materials and quantities" },
  { title: "Edit a wall", text: "Click a wall in the 3D view or the plan to select it: you can add a door or window on it, give it its own paint, tiles or panels, or place wall panels one at a time. Change a wall's length in the Room tab. In 3D the walls nearest you are cut away so you can see in.", where: "Click a wall, in 3D or the plan" },
  { title: "Final render", text: "Final render makes a finished picture of the 3D view on screen, at Full HD or 4K, with real lighting, shadows, reflections in mirrors and the ceiling lights on. It takes a minute or two; you can cancel it. Save the picture or send it to the customer.", where: "Final render… above the room (3D view)" },
  { title: "Give the customer a proposal", text: "Customer proposal makes pictures from inside the room, a plan to scale with every product numbered, the products and prices, labour and the total. Print it or save it as a PDF.", where: "Customer proposal… above the room" },
];

/** The optional first-use tour: offered once, can be skipped, and opened again from Help & about. */
export function Tutorial() {
  const [stage, setStage] = useState<"offer" | "tour" | "closed">(() => (tourSeen() ? "closed" : "offer"));
  const [i, setI] = useState(0);
  useEffect(() => {
    const open = () => { setI(0); setStage("tour"); };
    window.addEventListener(TOUR_EVENT, open);
    return () => window.removeEventListener(TOUR_EVENT, open);
  }, []);
  const close = () => { markSeen(); setStage("closed"); };
  if (stage === "closed") return null;
  if (stage === "offer") {
    return (
      <Modal title="Welcome to Handyman 3D Designer" onClose={close}>
        <div className="form tour">
          <Picture step={2} />
          <p>Would you like a short tour? Eight quick steps show how to create a room, add products, change finishes and make a quote. It takes about two minutes.</p>
          <p className="muted small">You can skip it now and open it any time from Help &amp; about.</p>
          <div className="tour-actions">
            <button className="btn" onClick={close}>Skip the tour</button>
            <button className="btn primary" onClick={() => setStage("tour")}>Show me</button>
          </div>
        </div>
      </Modal>
    );
  }
  const s = STEPS[i];
  return (
    <Modal title={`Tour: ${i + 1} of ${STEPS.length}`} onClose={close}>
      <div className="form tour">
        <Picture step={i} />
        <h3>{s.title}</h3>
        <p>{s.text}</p>
        <p className="muted small">Where: {s.where}</p>
        <div className="tour-dots" aria-hidden="true">{STEPS.map((_, k) => <span key={k} className={k === i ? "on" : ""} />)}</div>
        <div className="tour-actions">
          <button className="btn" onClick={close}>Close</button>
          <span style={{ flex: 1 }} />
          {i > 0 && <button className="btn" onClick={() => setI(i - 1)}>Back</button>}
          {i < STEPS.length - 1 ? <button className="btn primary" onClick={() => setI(i + 1)}>Next</button> : <button className="btn primary" onClick={close}>Finish</button>}
        </div>
      </div>
    </Modal>
  );
}
