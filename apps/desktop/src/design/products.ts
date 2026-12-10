import { ItemView, ProductConfig, ProductKind, RoomView } from "../api";

/** Library entries: what each product is called, a picture, and which options it has. */
export interface KindInfo {
  kind: ProductKind;
  name: string;
  blurb: string;
  /** Simple line drawing (100 × 100). */
  icon: string;
  widths: number[];
  hasFront: boolean;
  hasDoors: boolean;
  hasDrawers: boolean;
  hasShelves: boolean;
  hasWorktop: boolean;
  appliance: boolean;
  wallMounted: boolean;
}

const W_STD = [150, 300, 400, 450, 500, 600, 800, 1000];

export const KINDS: KindInfo[] = [
  { kind: "baseCabinet", name: "Base cabinet", blurb: "Floor cabinet with a door, shelf and worktop", icon: "M15 30h70v8H15zM20 38h60v42H20zM22 80h56v6H22zM62 50v14", widths: W_STD, hasFront: true, hasDoors: true, hasDrawers: true, hasShelves: true, hasWorktop: true, appliance: false, wallMounted: false },
  { kind: "wallCabinet", name: "Wall cabinet", blurb: "Cabinet fixed to the wall above the worktop", icon: "M18 15h64v50H18zM50 15v50M44 52v8M56 52v8", widths: W_STD, hasFront: true, hasDoors: true, hasDrawers: false, hasShelves: true, hasWorktop: false, appliance: false, wallMounted: true },
  { kind: "tallCabinet", name: "Tall cabinet", blurb: "Full-height larder or storage cabinet", icon: "M28 8h44v78H28zM28 38h44M64 22v10M64 46v12M30 86h40v6H30z", widths: [300, 400, 450, 500, 600], hasFront: true, hasDoors: true, hasDrawers: false, hasShelves: true, hasWorktop: false, appliance: false, wallMounted: false },
  { kind: "drawerCabinet", name: "Drawer cabinet", blurb: "Pan drawers under the worktop", icon: "M15 30h70v8H15zM20 38h60v42H20zM20 50h60M20 65h60M42 44h16M42 57h16M42 72h16", widths: [300, 400, 450, 500, 600, 800, 1000], hasFront: true, hasDoors: false, hasDrawers: true, hasShelves: false, hasWorktop: true, appliance: false, wallMounted: false },
  { kind: "sinkCabinet", name: "Sink cabinet", blurb: "Base cabinet with an inset sink and tap", icon: "M15 34h70v6H15zM30 34h40M48 34V18h12v6M20 40h60v40H20zM50 40v40M44 52v10M56 52v10", widths: [500, 600, 800, 1000, 1200], hasFront: true, hasDoors: true, hasDrawers: false, hasShelves: false, hasWorktop: true, appliance: false, wallMounted: false },
  { kind: "ovenCabinet", name: "Oven housing", blurb: "Built-in single oven in a base cabinet", icon: "M15 26h70v8H15zM20 34h60v52H20zM24 38h52v8H24zM24 50h52v26H24zM30 54h40", widths: [600], hasFront: true, hasDoors: false, hasDrawers: false, hasShelves: false, hasWorktop: true, appliance: true, wallMounted: false },
  { kind: "worktop", name: "Worktop", blurb: "A length of worktop, cut to size", icon: "M8 45h84v10H8z", widths: [600, 1000, 1200, 1800, 2400, 3000, 3600], hasFront: false, hasDoors: false, hasDrawers: false, hasShelves: false, hasWorktop: false, appliance: false, wallMounted: false },
  { kind: "hob", name: "Hob", blurb: "Induction or ceramic hob set into the worktop", icon: "M12 42h76v10H12zM32 47a8 4 0 1 0 0.1 0M68 47a8 4 0 1 0 0.1 0", widths: [300, 600, 700, 800, 900], hasFront: false, hasDoors: false, hasDrawers: false, hasShelves: false, hasWorktop: false, appliance: true, wallMounted: false },
  { kind: "fridge", name: "Fridge freezer", blurb: "Freestanding fridge freezer", icon: "M30 8h40v84H30zM30 50h40M62 20v20M62 58v16", widths: [550, 600, 700, 900], hasFront: false, hasDoors: false, hasDrawers: false, hasShelves: false, hasWorktop: false, appliance: true, wallMounted: false },
];

export const kindInfo = (k: string) => KINDS.find((x) => x.kind === k) as KindInfo;

export interface Option { key: string; name: string; swatch: string }
export const FRONTS: Option[] = [
  { key: "front.white-matt", name: "White matt", swatch: "#F1F0EC" },
  { key: "front.white-gloss", name: "White gloss", swatch: "#FAFAF8" },
  { key: "front.cashmere", name: "Cashmere", swatch: "#D8CDBC" },
  { key: "front.sage", name: "Sage green", swatch: "#8E9F87" },
  { key: "front.navy", name: "Navy", swatch: "#2B3A55" },
  { key: "front.graphite", name: "Graphite", swatch: "#4A4D52" },
  { key: "front.oak", name: "Oak effect", swatch: "#B88F62" },
];
export const WORKTOPS: Option[] = [
  { key: "worktop.oak", name: "Solid oak", swatch: "#B08354" },
  { key: "worktop.white-quartz", name: "White quartz", swatch: "#EEECE8" },
  { key: "worktop.black-granite", name: "Black granite", swatch: "#2A2A2C" },
  { key: "worktop.grey-concrete", name: "Concrete effect", swatch: "#9B9995" },
];
export const HANDLE_FINISHES: Option[] = [
  { key: "metal.brushed-steel", name: "Brushed steel", swatch: "#B4B7BA" },
  { key: "metal.black", name: "Matt black", swatch: "#1E1E1E" },
  { key: "metal.brass", name: "Brushed brass", swatch: "#B08D57" },
  { key: "metal.chrome", name: "Chrome", swatch: "#DADDE0" },
];
export const APPLIANCE_FINISHES: Option[] = [
  { key: "appliance.steel", name: "Stainless steel", swatch: "#C6C8CA" },
  { key: "appliance.white", name: "White", swatch: "#F4F4F2" },
  { key: "appliance.black", name: "Black", swatch: "#222325" },
  { key: "appliance.black-glass", name: "Black glass", swatch: "#16171A" },
];

/** True if a finish still has to be chosen before the product can be placed (no arbitrary colour is picked). */
export function needsVariant(c: ProductConfig): boolean {
  const k = kindInfo(c.kind);
  if (k.hasFront && !c.front) return true;
  if (k.appliance && !k.hasFront && !c.applianceFinish) return true;
  return false;
}

export const optionName = (list: Option[], key: string) => list.find((o) => o.key === key)?.name ?? "";

// ---- Where a product stands (mirrors the Rust ItemFrame)

export function frame(x: number, y: number, rotDeg: number, w: number, d: number) {
  const r = (rotDeg * Math.PI) / 180;
  const a = [Math.cos(r), Math.sin(r)];
  const f = [Math.sin(r), -Math.cos(r)];
  const plan = (lx: number, lz: number): [number, number] => {
    const u = lx - w / 2;
    const v = lz - d / 2;
    return [x + a[0] * u + f[0] * v, y + a[1] * u + f[1] * v];
  };
  return { a, f, plan, corners: [plan(0, 0), plan(w, 0), plan(w, d), plan(0, d)] as [number, number][] };
}

export function footprintDepth(c: ProductConfig): number {
  return c.worktop && c.kind !== "worktop" ? Math.max(c.depthMm, 600) : c.depthMm;
}

export interface Snap { x: number; y: number; rot: number; wall: string | null }

/**
 * Where a product goes when dropped near `p` (plan mm): against the nearest wall within reach,
 * facing into the room, kept inside the wall's ends and butted up to a neighbour if close.
 * A hob snaps onto a base unit below it. Otherwise it stays where the pointer is.
 */
export function snapItem(p: [number, number], c: ProductConfig, rot: number, room: RoomView, items: ItemView[], ignore: string | null): Snap {
  const w = c.widthMm;
  const d = footprintDepth(c);
  if (c.kind === "hob") {
    for (const it of items) {
      if (it.id === ignore || !["baseCabinet", "drawerCabinet", "ovenCabinet", "sinkCabinet"].includes(it.config.kind)) continue;
      if (pointIn(p, it.corners)) {
        const fr = frame(it.xMm, it.yMm, it.rotationDeg, it.config.widthMm, it.depthMm);
        const [x, y] = fr.plan(it.config.widthMm / 2, 40 + d / 2);
        return { x, y, rot: it.rotationDeg, wall: null };
      }
    }
  }
  let best: Snap | null = null;
  let bestDist = Infinity;
  for (const wall of room.walls) {
    const len = Math.hypot(wall.end[0] - wall.start[0], wall.end[1] - wall.start[1]);
    if (len < w) continue;
    const u = [(wall.end[0] - wall.start[0]) / len, (wall.end[1] - wall.start[1]) / len];
    const n = [-wall.outward[0], -wall.outward[1]];
    const rel = [p[0] - wall.start[0], p[1] - wall.start[1]];
    const s = rel[0] * u[0] + rel[1] * u[1];
    const t = rel[0] * n[0] + rel[1] * n[1];
    if (s < -w / 2 || s > len + w / 2 || t < -150 || t > d + 450) continue;
    const dist = Math.abs(t - d / 2);
    if (dist >= bestDist) continue;
    const r = (Math.atan2(n[0], -n[1]) * 180) / Math.PI;
    let sc = Math.max(w / 2, Math.min(len - w / 2, s));
    // Butt up to a neighbour standing against the same wall.
    for (const it of items) {
      if (it.id === ignore || Math.abs(((it.rotationDeg - r) % 360 + 540) % 360 - 180) > 1) continue;
      const along = it.corners.map((q) => (q[0] - wall.start[0]) * u[0] + (q[1] - wall.start[1]) * u[1]);
      const s0 = Math.min(...along);
      const s1 = Math.max(...along);
      if (Math.abs(sc - w / 2 - s1) < 90) sc = s1 + w / 2;
      else if (Math.abs(sc + w / 2 - s0) < 90) sc = s0 - w / 2;
    }
    const off = d / 2;
    bestDist = dist;
    best = { x: wall.start[0] + u[0] * sc + n[0] * off, y: wall.start[1] + u[1] * sc + n[1] * off, rot: r, wall: wall.label };
  }
  return best ?? { x: p[0], y: p[1], rot, wall: null };
}

export function pointIn(p: [number, number], poly: [number, number][]): boolean {
  let inside = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const [ax, ay] = poly[i];
    const [bx, by] = poly[j];
    if ((ay > p[1]) !== (by > p[1]) && p[0] < ((bx - ax) * (p[1] - ay)) / (by - ay) + ax) inside = !inside;
  }
  return inside;
}

/** Remembered choices per product type (sizes, colours), so the next one starts the same way. */
const KEY = "h3d.productChoices";
export function rememberedConfig(base: ProductConfig): ProductConfig {
  try {
    const all = JSON.parse(localStorage.getItem(KEY) ?? "{}") as Record<string, Partial<ProductConfig>>;
    return { ...base, ...(all[base.kind] ?? {}), kind: base.kind, source: base.source ?? null };
  } catch { return base; }
}
export function remember(c: ProductConfig) {
  // A real product's sizes and colours are its own; only home-made choices are remembered.
  if (c.source) return;
  try {
    const all = JSON.parse(localStorage.getItem(KEY) ?? "{}") as Record<string, Partial<ProductConfig>>;
    all[c.kind] = c;
    localStorage.setItem(KEY, JSON.stringify(all));
  } catch { /* not kept */ }
}
