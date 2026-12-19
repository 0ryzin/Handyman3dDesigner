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
  room?: "kitchen" | "bathroom" | "bedroom";
  /** Has ceramic or acrylic parts with a colour choice. */
  sanitary?: boolean;
  /** Types to choose from: [value, label]. */
  styles?: [string, string][];
  /** Can stand on the floor or hang on the wall. */
  mountings?: boolean;
  /** Basin choices (vanity units). */
  basins?: boolean;
  maxDoors?: number;
  drawerChoices?: number[];
  /** Can have a tap shown (included with the product, or chosen as an extra). */
  taps?: boolean;
  /** Shower tray waste position choice. */
  wastes?: boolean;
}

const W_STD = [150, 300, 400, 450, 500, 600, 800, 1000];

export const KINDS: KindInfo[] = [
  { kind: "baseCabinet", name: "Base cabinet", blurb: "Floor cabinet with a door, shelf and worktop", styles: [["", "Standard"], ["cornerLeft", "Corner unit (blank on the left)"], ["cornerRight", "Corner unit (blank on the right)"], ["lCornerLeft", "L-shaped corner unit (corner on the left)"], ["lCornerRight", "L-shaped corner unit (corner on the right)"]], icon: "M15 30h70v8H15zM20 38h60v42H20zM22 80h56v6H22zM62 50v14", widths: W_STD, hasFront: true, hasDoors: true, hasDrawers: true, hasShelves: true, hasWorktop: true, appliance: false, wallMounted: false },
  { kind: "wallCabinet", name: "Wall cabinet", blurb: "Cabinet fixed to the wall above the worktop", styles: [["", "Standard"], ["cornerLeft", "Corner unit (blank on the left)"], ["cornerRight", "Corner unit (blank on the right)"], ["lCornerLeft", "L-shaped corner unit (corner on the left)"], ["lCornerRight", "L-shaped corner unit (corner on the right)"]], icon: "M18 15h64v50H18zM50 15v50M44 52v8M56 52v8", widths: W_STD, hasFront: true, hasDoors: true, hasDrawers: false, hasShelves: true, hasWorktop: false, appliance: false, wallMounted: true },
  { kind: "tallCabinet", name: "Tall cabinet", blurb: "Full-height larder or storage cabinet", icon: "M28 8h44v78H28zM28 38h44M64 22v10M64 46v12M30 86h40v6H30z", widths: [300, 400, 450, 500, 600], hasFront: true, hasDoors: true, hasDrawers: false, hasShelves: true, hasWorktop: false, appliance: false, wallMounted: false },
  { kind: "drawerCabinet", name: "Drawer cabinet", blurb: "Pan drawers under the worktop", icon: "M15 30h70v8H15zM20 38h60v42H20zM20 50h60M20 65h60M42 44h16M42 57h16M42 72h16", widths: [300, 400, 450, 500, 600, 800, 1000], hasFront: true, hasDoors: false, hasDrawers: true, hasShelves: false, hasWorktop: true, appliance: false, wallMounted: false },
  { kind: "sinkCabinet", name: "Sink cabinet", blurb: "Base cabinet for a sink (add the sink on its worktop)", icon: "M15 34h70v6H15zM30 34h40M48 34V18h12v6M20 40h60v40H20zM50 40v40M44 52v10M56 52v10", widths: [500, 600, 800, 1000, 1200], hasFront: true, hasDoors: true, hasDrawers: false, hasShelves: false, hasWorktop: true, appliance: false, wallMounted: false },
  { kind: "ovenCabinet", name: "Oven housing", blurb: "Built-in single oven in a base cabinet", icon: "M15 26h70v8H15zM20 34h60v52H20zM24 38h52v8H24zM24 50h52v26H24zM30 54h40", widths: [600], hasFront: true, hasDoors: false, hasDrawers: false, hasShelves: false, hasWorktop: true, appliance: true, wallMounted: false },
  { kind: "worktop", name: "Worktop", blurb: "A length of worktop, cut to size", icon: "M8 45h84v10H8z", widths: [600, 1000, 1200, 1800, 2400, 3000, 3600], hasFront: false, hasDoors: false, hasDrawers: false, hasShelves: false, hasWorktop: false, appliance: false, wallMounted: false },
  { kind: "hob", name: "Hob", blurb: "Induction or ceramic hob set into the worktop", icon: "M12 42h76v10H12zM32 47a8 4 0 1 0 0.1 0M68 47a8 4 0 1 0 0.1 0", widths: [300, 600, 700, 800, 900], hasFront: false, hasDoors: false, hasDrawers: false, hasShelves: false, hasWorktop: false, appliance: true, wallMounted: false },
  { kind: "sink", name: "Sink", blurb: "Inset, undermount or flush; sits in the worktop, which is cut out to suit it", styles: [["inset", "Inset (drop-in)"], ["undermount", "Undermount"], ["flush", "Flush-mounted"]], icon: "M10 40h80v8H10zM16 40c0 18 6 24 26 24s26-6 26-24M74 44h12M74 47h12M44 40V24h10v6", widths: [500, 600, 860, 950, 1000, 1160], hasFront: false, hasDoors: false, hasDrawers: false, hasShelves: false, hasWorktop: false, appliance: false, wallMounted: false },
  { kind: "hood", name: "Cooker hood", blurb: "Chimney, angled, canopy or visor hood over the hob", icon: "M44 8h12v36H44zM20 56l24-12h12l24 12v6H20z", widths: [600, 700, 900], hasFront: false, hasDoors: false, hasDrawers: false, hasShelves: false, hasWorktop: false, appliance: true, wallMounted: true, styles: [["chimney", "Chimney"], ["angled", "Angled glass"], ["canopy", "Canopy (built in)"], ["visor", "Visor"]] },
  { kind: "fridge", name: "Fridge freezer", blurb: "Freestanding fridge freezer", icon: "M30 8h40v84H30zM30 50h40M62 20v20M62 58v16", widths: [550, 600, 700, 900], hasFront: false, hasDoors: false, hasDrawers: false, hasShelves: false, hasWorktop: false, appliance: true, wallMounted: false },
];

const NO = { hasFront: false, hasDoors: false, hasDrawers: false, hasShelves: false, hasWorktop: false, appliance: false, wallMounted: false };
KINDS.push(
  { ...NO, kind: "vanityUnit", room: "bathroom", name: "Vanity unit", blurb: "Cabinet with a basin, on the floor or on the wall", icon: "M14 34h72v10H14zM32 38h36M20 44h60v34H20zM50 44v34M44 56v8M56 56v8", widths: [400, 500, 600, 800, 1000, 1200], hasFront: true, hasDoors: true, hasDrawers: true, sanitary: true, mountings: true, basins: true, taps: true, drawerChoices: [0, 1, 2, 3] },
  { ...NO, kind: "toilet", room: "bathroom", name: "Toilet", blurb: "Close-coupled, back-to-wall or wall-hung", icon: "M34 12h32v26H34zM28 46h44c0 20-10 30-22 30S28 66 28 46zM40 76h20v12H40z", widths: [350, 360, 380, 400], sanitary: true, styles: [["closeCoupled", "Close-coupled"], ["backToWall", "Back to wall"], ["wallHung", "Wall-hung"]] },
  { ...NO, kind: "basin", room: "bathroom", name: "Basin", blurb: "Basin on a pedestal or on the wall", icon: "M16 30h68c0 14-14 22-34 22S16 44 16 30zM44 52h12v36H44z", widths: [450, 500, 550, 600], sanitary: true, taps: true, styles: [["pedestal", "Full pedestal"], ["semiPedestal", "Semi-pedestal"], ["wallHung", "Wall-hung"], ["countertop", "Countertop"], ["semiRecessed", "Semi-recessed"], ["vanityTop", "Vanity top (basin built in)"]] },
  { ...NO, kind: "bath", room: "bathroom", name: "Bath", blurb: "Straight bath with a panel, or freestanding", icon: "M8 40h84v8H8zM12 48h76v24H12z", widths: [1500, 1600, 1700, 1800], sanitary: true, taps: true, styles: [["straight", "Straight with panel"], ["freestanding", "Freestanding"], ["pShapedLeft", "P-shaped shower bath (shower end on the left)"], ["pShapedRight", "P-shaped shower bath (shower end on the right)"], ["lShapedLeft", "L-shaped shower bath (square shower end on the left)"], ["lShapedRight", "L-shaped shower bath (square shower end on the right)"]] },
  { ...NO, kind: "showerTray", room: "bathroom", name: "Shower tray", blurb: "Square, rectangular or quadrant tray", icon: "M14 30h72v40H14zM50 50m-5 0a5 5 0 1 0 10 0a5 5 0 1 0-10 0", widths: [760, 800, 900, 1000, 1200, 1400], sanitary: true, wastes: true, styles: [["rectangle", "Square or rectangle"], ["quadrant", "Quadrant"]] },
  { ...NO, kind: "mirror", room: "bathroom", name: "Mirror", blurb: "Rectangle, rounded, pill or round; framed or lit", icon: "M30 12h40v62H30zM36 20l10-6M36 30l18-12", widths: [400, 500, 600, 800, 1000, 1200], wallMounted: true },
  { ...NO, kind: "mirrorCabinet", room: "bathroom", name: "Mirror cabinet", blurb: "Wall cabinet with mirrored doors", icon: "M18 16h64v50H18zM50 16v50M24 24l10-6M56 24l10-6", widths: [400, 500, 600, 800, 1000, 1200], hasFront: true, wallMounted: true },
  { ...NO, kind: "bathroomWallCabinet", room: "bathroom", name: "Bathroom wall cabinet", blurb: "Storage cabinet on the wall", icon: "M22 14h56v54H22zM50 14v54M44 36v8M56 36v8", widths: [300, 400, 500, 600, 800], hasFront: true, hasDoors: true, hasShelves: true, maxDoors: 2, wallMounted: true },
  { ...NO, kind: "tallBathroomCabinet", room: "bathroom", name: "Tall bathroom cabinet", blurb: "Tall storage unit on the floor", icon: "M34 6h32v80H34zM60 36v12M36 86h28v6H36z", widths: [300, 350, 400, 500, 600], hasFront: true, hasDoors: true, hasShelves: true, maxDoors: 2 },
  { ...NO, kind: "towelRail", room: "bathroom", name: "Heated towel rail", blurb: "Ladder rail: central heating, electric or dual fuel", icon: "M34 10v76M66 10v76M34 20h32M34 28h32M34 36h32M34 50h32M34 58h32M34 66h32", widths: [400, 450, 500, 600, 750], wallMounted: true },
  { ...NO, kind: "radiator", room: "bathroom", name: "Radiator", blurb: "Single, double panel or column radiator", icon: "M10 30h80v40H10zM20 30v40M30 30v40M40 30v40M50 30v40M60 30v40M70 30v40M80 30v40", widths: [400, 500, 600, 800, 1000, 1200, 1400], wallMounted: true },
  { ...NO, kind: "accessory", room: "bathroom", name: "Bathroom accessory", blurb: "Towel bar, ring, roll holder, hook or glass shelf", icon: "M20 44h60M26 40v8M74 40v8M50 70m-10 0a10 10 0 1 0 20 0a10 10 0 1 0-20 0", widths: [150, 300, 450, 600], wallMounted: true },
  { ...NO, kind: "wardrobe", room: "bedroom", name: "Wardrobe", blurb: "Hinged or sliding doors", icon: "M24 8h52v80H24zM50 8v80M44 44v10M56 44v10", widths: [500, 600, 800, 1000, 1200, 1500, 2000], hasFront: true, hasDoors: true, hasDrawers: true, maxDoors: 4, drawerChoices: [0, 1, 2], styles: [["", "Hinged doors"], ["sliding", "Sliding doors"]] },
  { ...NO, kind: "chestOfDrawers", room: "bedroom", name: "Chest of drawers", blurb: "Drawers stacked in a chest", icon: "M20 20h60v66H20zM20 36h60M20 52h60M20 68h60", widths: [400, 600, 800, 1000, 1200, 1600], hasFront: true, hasDrawers: true, drawerChoices: [2, 3, 4, 5, 6, 8], styles: [["", "One column"], ["twoColumns", "Two small drawers on top"], ["grid", "Two columns"]] },
  { ...NO, kind: "bed", room: "bedroom", name: "Bed", blurb: "Bed frame with mattress, shown made up", icon: "M12 30h8v56h-8zM20 56h68v20H20zM20 50h20v6H20zM88 60v26M12 86h76", widths: [960, 1200, 1400, 1600, 1800, 2000], hasFront: true, styles: [["", "Panel headboard"], ["upholstered", "Upholstered"], ["storage", "Storage bed (side drawers)"]] },
  { ...NO, kind: "shelving", room: "bedroom", name: "Shelving unit", blurb: "Open shelves (bookcase)", icon: "M24 8h52v80H24zM24 28h52M24 48h52M24 68h52", widths: [400, 600, 800, 1000, 1200], hasFront: true },
  { ...NO, kind: "bedsideTable", room: "bedroom", name: "Bedside table", blurb: "Small chest beside the bed", icon: "M30 36h40v48H30zM30 56h40M44 46h12M44 68h12", widths: [350, 400, 450, 500], hasFront: true, hasDrawers: true, drawerChoices: [1, 2, 3] },
);
for (const k of KINDS) k.room = k.room ?? "kitchen";

export const SANITARY: Option[] = [
  { key: "sanitary.white", name: "White", swatch: "#F7F7F5" },
  { key: "sanitary.ivory", name: "Ivory", swatch: "#F0EAD9" },
  { key: "sanitary.matt-grey", name: "Matt grey", swatch: "#8C8D8E" },
  { key: "sanitary.matt-black", name: "Matt black", swatch: "#262628" },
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
  { key: "front.dust-grey", name: "Dust grey", swatch: "#A9A8A3" },
  { key: "front.off-white", name: "Off-white", swatch: "#EEEAE0" },
  { key: "front.grey-beige", name: "Grey-beige", swatch: "#B4AC9F" },
  { key: "front.black-brown", name: "Black-brown", swatch: "#3A312C" },
  { key: "front.grey-gloss", name: "Grey gloss", swatch: "#9A9C9E" },
  { key: "front.walnut", name: "Walnut effect", swatch: "#6F4E37" },
  { key: "front.black", name: "Black", swatch: "#242527" },
];
export const WORKTOPS: Option[] = [
  { key: "worktop.oak", name: "Solid oak", swatch: "#B08354" },
  { key: "worktop.white-quartz", name: "White quartz", swatch: "#EEECE8" },
  { key: "worktop.black-granite", name: "Black granite", swatch: "#2A2A2C" },
  { key: "worktop.grey-concrete", name: "Concrete effect", swatch: "#9B9995" },
];
/** Real worktop products from the library (set once the library has loaded). */
export interface RealWorktop { key: string; name: string; retailer: string; code: string; config: ProductConfig }
export let REAL_WORKTOPS: RealWorktop[] = [];
export function setRealWorktops(list: RealWorktop[]) { REAL_WORKTOPS = list; }
/** The worktop details a base unit takes from a worktop product (its `worktop…` options). */
export function worktopOptions(c: ProductConfig): Record<string, string> {
  return Object.fromEntries(Object.entries(c.options ?? {}).filter(([k]) => k.startsWith("worktop")));
}
/** The name of a unit's worktop (a real product's name, or the generic finish's). */
export function worktopName(c: ProductConfig): string {
  const real = REAL_WORKTOPS.find((w) => w.config.worktopFinish === c.worktopFinish);
  return real ? real.name : optionName(WORKTOPS, c.worktopFinish);
}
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
  if (k.sanitary && !k.hasFront && !c.sanitary) return true;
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

/** Where a sink's bowls lie across its width (as the engine draws it): the drainer takes 42%. */
export function sinkBowlZone(c: ProductConfig): [number, number] {
  const w = c.widthMm;
  const sides = c.options?.drainerSides ?? "";
  let drainer = c.options?.drainer ?? "right";
  if (c.style === "undermount" || sides === "none") drainer = "none";
  else if (sides === "both" && drainer === "none") drainer = "right";
  else if ((sides === "left" || sides === "right")) drainer = sides;
  const dw = drainer === "none" ? 0 : Math.round(w * 0.42);
  return drainer === "left" ? [dw, w] : drainer === "none" ? [0, w] : [0, w - dw];
}

/** An L-shaped corner wall unit fills a square in the corner. */
export function isLCorner(c: ProductConfig): boolean { return (c.kind === "wallCabinet" || c.kind === "baseCabinet") && (c.style === "lCornerLeft" || c.style === "lCornerRight"); }
export function footprintDepth(c: ProductConfig): number {
  if (isLCorner(c)) return Math.max(c.depthMm, c.widthMm);
  return c.worktop && c.kind !== "worktop" ? Math.max(c.depthMm, 600) : c.depthMm;
}

export interface Snap {
  x: number; y: number; rot: number; wall: string | null;
  /** Changes that line it up with its neighbours (legs levelled, wall units' tops lined up, sitting on a unit). */
  patch?: Partial<ProductConfig>;
  /** What was lined up, in plain words (shown while placing). */
  note?: string;
}

const FLOOR_UNITS = ["baseCabinet", "drawerCabinet", "sinkCabinet", "ovenCabinet"];
const TOP_LINE_UNITS = ["wallCabinet", "tallCabinet"];
/** A floor unit's leg height (150 mm unless levelled). */
export function legMm(c: ProductConfig): number { const v = Number(c.options?.legMm); return Number.isFinite(v) && v > 0 ? v : 150; }
/** Worktop depth from the wall: the worktop product's own (600, 616, 620…), else 600. */
export function worktopD(c: ProductConfig): number { const v = Number(c.options?.worktopD); return Number.isFinite(v) && v > 0 ? Math.min(700, Math.max(560, v)) : 600; }
/** Worktop thickness: the worktop product's own (from its `worktopT`), else the standard 38 mm. */
export function worktopT(c: ProductConfig): number { const v = Number(c.options?.worktopT); return Number.isFinite(v) && v > 0 ? Math.min(60, Math.max(10, v)) : 38; }
/** Bottom and top of a product above the floor (with its worktop). */
function band(c: ProductConfig): [number, number] {
  const b = c.elevationMm || 0;
  return [b, b + c.heightMm + (c.worktop && c.kind !== "worktop" ? worktopT(c) : 0)];
}
/** The top of a unit's body (not its worktop) above the floor. */
function bodyTop(c: ProductConfig): number { return (c.elevationMm || 0) + c.heightMm; }
/** The surface a countertop basin stands on: a vanity's top or a base unit's worktop. */
function surfaceTop(c: ProductConfig): number | null {
  if (c.kind === "vanityUnit") return c.basin === "none" || !c.basin ? bodyTop(c) + 20 : null;
  if (FLOOR_UNITS.includes(c.kind) && c.worktop) return bodyTop(c) + worktopT(c);
  return null;
}

/**
 * Lines a product up with the units next to it on the same wall, as a fitter would:
 * floor units are levelled on their adjustable legs (within 80 mm) so tops and worktops run
 * through; wall units hang with their tops in line with the wall or tall units beside them.
 */
function alignWithNeighbours(c: ProductConfig, sc: number, w: number, neighbours: { item: ItemView; s0: number; s1: number }[], around: ItemView[] = []): { patch?: Partial<ProductConfig>; note?: string } {
  const touching = neighbours.filter((n) => Math.abs(n.s1 - (sc - w / 2)) < 2 || Math.abs(n.s0 - (sc + w / 2)) < 2);
  if (FLOOR_UNITS.includes(c.kind) && c.plinth) {
    // A unit beside it on the same wall first; otherwise one it meets round a corner, so the
    // worktops of an L-shaped run meet at the same height.
    const isFloor = (it: ItemView) => FLOOR_UNITS.includes(it.config.kind) && it.config.plinth;
    const n = touching.find((t) => isFloor(t.item)) ?? (() => { const it = around.find(isFloor); return it ? { item: it } : undefined; })();
    if (!n) return {};
    const delta = bodyTop(n.item.config) - bodyTop(c);
    if (Math.abs(delta) < 0.5) return { note: "level with the unit next to it" };
    const leg = legMm(c) + delta;
    if (Math.abs(delta) > 80 || leg < 80 || leg > 250) return { note: `${Math.round(Math.abs(delta))} mm ${delta > 0 ? "lower" : "higher"} than the unit next to it (too much to level on its legs)` };
    return { patch: { heightMm: c.heightMm + delta, options: { ...(c.options ?? {}), legMm: String(Math.round(leg)) } }, note: `levelled with the unit next to it (legs ${Math.round(leg)} mm)` };
  }
  if (c.kind === "wallCabinet") {
    const n = touching.find((t) => TOP_LINE_UNITS.includes(t.item.config.kind)) ?? neighbours.find((t) => t.item.config.kind === "wallCabinet");
    if (!n) return {};
    const elev = bodyTop(n.item.config) - c.heightMm;
    if (Math.abs(elev - c.elevationMm) < 0.5) return { note: "top in line with the wall units" };
    if (elev < 1000) return {};
    return { patch: { elevationMm: Math.round(elev) }, note: "top in line with the units beside it" };
  }
  return {};
}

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
        const top = bodyTop(it.config) + (it.config.worktop ? worktopT(it.config) : 0);
        return { x, y, rot: it.rotationDeg, wall: null, patch: top !== c.elevationMm ? { elevationMm: Math.round(top) } : undefined, note: `set into the worktop of ${it.id}` };
      }
    }
  }
  if (c.kind === "sink") {
    // A sink sits in a worktop: over the base unit under the pointer, its bowl centred on that unit
    // (or wherever along the worktop it's pointed, once more than 80 mm away), set back to the
    // middle of the worktop's depth. The engine checks the cabinet under the bowl.
    for (const it of items) {
      if (it.id === ignore || !FLOOR_UNITS.includes(it.config.kind) || !it.config.worktop || isLCorner(it.config)) continue;
      if (!pointIn(p, it.corners)) continue;
      const fr = frame(it.xMm, it.yMm, it.rotationDeg, it.config.widthMm, it.depthMm);
      const local = (p[0] - fr.plan(0, 0)[0]) * fr.a[0] + (p[1] - fr.plan(0, 0)[1]) * fr.a[1];
      const [b0, b1] = sinkBowlZone(c);
      const bowlMid = (b0 + b1) / 2;
      // Where the bowl's centre goes along this unit.
      let at = Math.abs(local - it.config.widthMm / 2) < 80 ? it.config.widthMm / 2 : local;
      at = Math.max(Math.min(at, it.config.widthMm - (b1 - b0) / 2), (b1 - b0) / 2);
      // Centred in the worktop's depth, or further back if the bowl would reach the cabinet's front.
      const bowlFront = c.depthMm - (c.style === "undermount" ? 8 : 25);
      const z = Math.max(20, Math.min(Math.max(20, (worktopD(it.config) - c.depthMm) / 2), it.config.depthMm - 18 - 23 - bowlFront));
      const [x, y] = fr.plan(at - bowlMid + c.widthMm / 2, z + c.depthMm / 2);
      const top = bodyTop(it.config) + worktopT(it.config);
      return { x, y, rot: it.rotationDeg, wall: null, patch: top !== c.elevationMm ? { elevationMm: Math.round(top) } : undefined, note: `set into the worktop over ${it.id}${at === it.config.widthMm / 2 ? " (bowl centred)" : ""}` };
    }
  }
  if (c.kind === "basin" && c.style === "countertop") {
    // A countertop basin stands on a vanity unit's top (or a worktop), centred, near the back.
    for (const it of items) {
      if (it.id === ignore) continue;
      const top = surfaceTop(it.config);
      if (top == null || !pointIn(p, it.corners)) continue;
      const fr = frame(it.xMm, it.yMm, it.rotationDeg, it.config.widthMm, it.depthMm);
      const back = Math.max(60, Math.min(it.depthMm - d, 90));
      const [x, y] = fr.plan(it.config.widthMm / 2, back + d / 2);
      const over = d > it.depthMm + 5 || c.widthMm > it.config.widthMm + 5;
      return { x, y, rot: it.rotationDeg, wall: null, patch: { elevationMm: Math.round(top) }, note: over ? `standing on ${it.id}, but it's bigger than that unit's top (${c.widthMm} × ${d} mm on ${it.config.widthMm} × ${Math.round(it.depthMm)} mm)` : `standing on ${it.id}` };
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
    // Butt up to anything in the way along this wall at the same height: a neighbour against the
    // same wall, or the end of a run on the next wall reaching into the corner (so a unit meets
    // a corner unit's front instead of overlapping it).
    const [lo, hi] = band(c);
    const obstacles = items
      .filter((it) => it.id !== ignore)
      .filter((it) => { const [a, b] = band(it.config); return b - lo > 1 && hi - a > 1; })
      .map((it) => {
        const along = it.corners.map((q) => (q[0] - wall.start[0]) * u[0] + (q[1] - wall.start[1]) * u[1]);
        const from = it.corners.map((q) => (q[0] - wall.start[0]) * n[0] + (q[1] - wall.start[1]) * n[1]);
        return { s0: Math.min(...along), s1: Math.max(...along), f0: Math.min(...from), f1: Math.max(...from) };
      })
      .filter((o) => o.f0 < d - 1 && o.f1 > 1);
    const fit = fitAlong(sc, w, len, obstacles);
    sc = fit.sc;
    const off = d / 2;
    bestDist = dist;
    const neighbours = items
      .filter((it) => it.id !== ignore && Math.abs(((it.rotationDeg - r) % 360 + 540) % 360 - 180) <= 1)
      .map((it) => {
        const along = it.corners.map((q) => (q[0] - wall.start[0]) * u[0] + (q[1] - wall.start[1]) * u[1]);
        const from = it.corners.map((q) => (q[0] - wall.start[0]) * n[0] + (q[1] - wall.start[1]) * n[1]);
        return { item: it, s0: Math.min(...along), s1: Math.max(...along), back: Math.min(...from) };
      })
      .filter((x) => x.back < 5);
    const x = wall.start[0] + u[0] * sc + n[0] * off, y = wall.start[1] + u[1] * sc + n[1] * off;
    const around = touchingFootprints(frame(x, y, r, w, d).corners, items.filter((it) => it.id !== ignore));
    const al = fit.full ? { note: `there's no gap ${w} mm wide left along this wall` } : alignWithNeighbours(c, sc, w, neighbours, around);
    best = { x, y, rot: r, wall: wall.label, ...al };
  }
  return best ?? { x: p[0], y: p[1], rot, wall: null };
}

/** Items whose footprint touches (or comes within 3 mm of) this outline, on any wall. */
function touchingFootprints(corners: [number, number][], items: ItemView[]): ItemView[] {
  const box = (q: [number, number][]) => [Math.min(...q.map((p) => p[0])), Math.min(...q.map((p) => p[1])), Math.max(...q.map((p) => p[0])), Math.max(...q.map((p) => p[1]))];
  const [ax0, ay0, ax1, ay1] = box(corners);
  return items.filter((it) => {
    const [bx0, by0, bx1, by1] = box(it.corners);
    return Math.max(bx0 - ax1, ax0 - bx1, 0) < 3 && Math.max(by0 - ay1, ay0 - by1, 0) < 3;
  });
}

/**
 * Where along a wall (centre `sc`, width `w`, wall length `len`) a unit can go without overlapping
 * anything already there: the nearest position in a gap wide enough for it, butted up to the
 * gap's end (a neighbour or the corner) when within 90 mm. `full` when no gap is wide enough.
 */
export function fitAlong(sc: number, w: number, len: number, obstacles: { s0: number; s1: number }[]): { sc: number; full: boolean } {
  const taken = obstacles.map((o) => [Math.max(0, o.s0), Math.min(len, o.s1)] as [number, number]).filter(([a, b]) => b - a > 1).sort((a, b) => a[0] - b[0]);
  const gaps: [number, number][] = [];
  let at = 0;
  for (const [a, b] of taken) { if (a - at > 0) gaps.push([at, a]); at = Math.max(at, b); }
  if (len - at > 0) gaps.push([at, len]);
  let best: number | null = null;
  for (const [a, b] of gaps) {
    if (b - a < w - 2) continue;
    let x = Math.max(a + w / 2, Math.min(b - w / 2, sc));
    if (x - w / 2 - a < 90) x = a + w / 2;
    else if (b - (x + w / 2) < 90) x = b - w / 2;
    if (best == null || Math.abs(x - sc) < Math.abs(best - sc)) best = x;
  }
  return best == null ? { sc: Math.max(w / 2, Math.min(len - w / 2, sc)), full: true } : { sc: best, full: false };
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
