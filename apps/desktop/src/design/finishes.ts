import * as THREE from "three";

/**
 * The finish library: floors and wall finishes the user can pick, each with a picture swatch and a
 * 3D material. Textures are drawn here (no image files are copied from anywhere), sized in real
 * millimetres so a 600 mm tile looks 600 mm in the room. The engine stores only the finish key.
 */

type Tex =
  | { kind: "paint"; color: string }
  | { kind: "stipple"; color: string }
  | { kind: "planks"; colors: string[]; plankW: number; plankL: number; seam: string }
  | { kind: "herringbone"; colors: string[]; plankW: number; plankL: number; seam: string }
  | { kind: "tiles"; color: string; vary: number; grout: string; w: number; h: number; joint: number; bond?: "stack" | "brick"; veins?: string }
  | { kind: "carpet"; color: string }
  | { kind: "vinyl"; color: string; mottle: string }
  | { kind: "panel"; color: string; groove: number; grooveColor: string; slats?: boolean }
  | { kind: "stone"; color: string; vein: string; sheet: number; sheetH?: number; veins?: number }
  | { kind: "quartz"; color: string; fleck: string; sparkle?: boolean }
  | { kind: "granite"; colors: string[]; base: string }
  | { kind: "veneer"; colors: string[]; grain: string }
  /** Wood-effect laminate print: long boards (no end joints in a worktop's length). */
  | { kind: "boards"; colors: string[]; boardW: number; straight?: boolean; knots?: number; highlight?: string }
  /** Solid wood block worktop: narrow staves finger-jointed end to end. */
  | { kind: "staves"; colors: string[]; staveW: number; minL: number; maxL: number }
  /** Chevron: planks meeting in V shapes. */
  | { kind: "chevron"; colors: string[]; plankW: number; plankL: number }
  /** Stone and concrete effects: soft clouds of a few tones with fine dark pores. */
  | { kind: "concrete"; color: string; tones: string[]; fleck: string; streaks?: boolean };

export interface Finish {
  key: string;
  name: string;
  group: string;
  surface: "floor" | "wall" | "product";
  /** Room types where it is suggested first (others can still choose it). */
  suits?: string[];
  roughness: number;
  tex: Tex;
  /** Other surfaces it can also go on (real products usable on floors and walls). */
  also?: ("floor" | "wall")[];
  /** A real retailer product this finish is. */
  product?: { retailer: string; code: string; url: string; pricePence: number; size: string };
}

const F = (surface: "floor" | "wall" | "product", group: string, key: string, name: string, roughness: number, tex: Tex, suits?: string[]): Finish =>
  ({ key, name, group, surface, roughness, tex, suits });

export const FINISHES: Finish[] = [
  // ---- Floors
  F("floor", "Laminate", "floor.oak-natural", "Natural oak laminate", 0.55, { kind: "planks", colors: ["#BC9366", "#C1986B", "#B78E61", "#C39C70"], plankW: 190, plankL: 1380, seam: "#8A6845" }),
  F("floor", "Laminate", "floor.laminate-grey-oak", "Grey oak laminate", 0.55, { kind: "planks", colors: ["#A8A39B", "#ADA89F", "#A39E96", "#B0AAA1"], plankW: 190, plankL: 1380, seam: "#7A766F" }),
  F("floor", "Wood flooring", "floor.wood-walnut", "Walnut wood flooring", 0.45, { kind: "planks", colors: ["#6B4A33", "#76533A", "#5F422D", "#7A573D"], plankW: 140, plankL: 900, seam: "#3E2A1C" }),
  F("floor", "Wood flooring", "floor.wood-light-ash", "Light ash wood flooring", 0.5, { kind: "planks", colors: ["#D9C4A2", "#E0CDAD", "#D2BC98", "#DCC7A6"], plankW: 180, plankL: 1200, seam: "#9F8A68" }),
  F("floor", "LVT", "floor.lvt-rustic-oak", "Rustic oak LVT", 0.5, { kind: "planks", colors: ["#9F774F", "#A57D54", "#987149", "#A98157"], plankW: 180, plankL: 1220, seam: "#674A30" }),
  F("floor", "LVT", "floor.lvt-stone-grey", "Grey stone LVT tile", 0.6, { kind: "tiles", color: "#9A9893", vary: 0.06, grout: "#7E7C78", w: 600, h: 300, joint: 2, bond: "brick" }),
  F("floor", "Vinyl", "floor.grey-vinyl", "Grey vinyl", 0.65, { kind: "vinyl", color: "#8E9092", mottle: "#7E8082" }),
  F("floor", "Vinyl", "floor.vinyl-concrete", "Concrete-effect vinyl", 0.7, { kind: "vinyl", color: "#A8A49E", mottle: "#96928C" }),
  F("floor", "Ceramic tiles", "floor.ceramic-white", "White ceramic tiles 300 × 300", 0.35, { kind: "tiles", color: "#EEEEEA", vary: 0.03, grout: "#C9C7C2", w: 300, h: 300, joint: 3 }),
  F("floor", "Ceramic tiles", "floor.ceramic-terracotta", "Terracotta tiles 330 × 330", 0.6, { kind: "tiles", color: "#B5653F", vary: 0.12, grout: "#D6C7B2", w: 330, h: 330, joint: 6 }),
  F("floor", "Porcelain tiles", "tile.grey-porcelain", "Grey porcelain tiles 600 × 600", 0.4, { kind: "tiles", color: "#9A9C9E", vary: 0.04, grout: "#808284", w: 600, h: 600, joint: 2 }),
  F("floor", "Porcelain tiles", "floor.porcelain-light-stone", "Light stone porcelain 600 × 600", 0.45, { kind: "tiles", color: "#D8D0C2", vary: 0.05, grout: "#BDB4A6", w: 600, h: 600, joint: 2, veins: "#C5BBAA" }),
  F("floor", "Porcelain tiles", "floor.porcelain-marble", "Marble-effect porcelain 600 × 1200", 0.25, { kind: "tiles", color: "#ECEBE8", vary: 0.02, grout: "#D2D0CC", w: 1200, h: 600, joint: 2, veins: "#BDBCB8" }),
  F("floor", "Carpet", "floor.carpet-grey", "Soft grey carpet", 0.95, { kind: "carpet", color: "#8C8F94" }, ["bedroom", "other"]),
  F("floor", "Carpet", "floor.carpet-oatmeal", "Oatmeal carpet", 0.95, { kind: "carpet", color: "#C9BBA4" }, ["bedroom", "other"]),

  // ---- Walls
  F("wall", "Paint", "paint.warm-white", "Warm white", 0.9, { kind: "paint", color: "#F2EEE6" }),
  F("wall", "Paint", "paint.ceiling-white", "Brilliant white", 0.9, { kind: "paint", color: "#FAFAF8" }),
  F("product", "Ceiling", "ceiling.stipple-white", "Textured (stippled) white ceiling", 0.95, { kind: "stipple", color: "#F4F3EF" }),
  F("wall", "Paint", "paint.sage-green", "Sage green", 0.9, { kind: "paint", color: "#9DAF94" }),
  F("wall", "Paint", "paint.navy", "Deep navy", 0.9, { kind: "paint", color: "#24324A" }),
  F("wall", "Paint", "paint.dove-grey", "Dove grey", 0.9, { kind: "paint", color: "#BDBAB3" }),
  F("wall", "Paint", "paint.duck-egg", "Duck egg blue", 0.9, { kind: "paint", color: "#B9CFCB" }),
  F("wall", "Paint", "paint.terracotta", "Soft terracotta", 0.9, { kind: "paint", color: "#C98B6B" }),
  F("wall", "Ceramic wall tiles", "tile.white-gloss", "White gloss tiles 200 × 250", 0.15, { kind: "tiles", color: "#F4F6F7", vary: 0.02, grout: "#D9DCDE", w: 200, h: 250, joint: 2 }, ["bathroom", "kitchen"]),
  F("wall", "Ceramic wall tiles", "wall.metro-white", "White metro tiles 75 × 150", 0.15, { kind: "tiles", color: "#F6F6F3", vary: 0.03, grout: "#CFCFCA", w: 150, h: 75, joint: 2, bond: "brick" }, ["bathroom", "kitchen"]),
  F("wall", "Ceramic wall tiles", "wall.metro-sage", "Sage metro tiles 75 × 300", 0.2, { kind: "tiles", color: "#8FA88F", vary: 0.07, grout: "#E4E2DC", w: 300, h: 75, joint: 2, bond: "brick" }, ["bathroom", "kitchen"]),
  F("wall", "Ceramic wall tiles", "wall.square-blue", "Blue square tiles 100 × 100", 0.15, { kind: "tiles", color: "#4E6E8E", vary: 0.06, grout: "#E8E8E4", w: 100, h: 100, joint: 2 }, ["bathroom", "kitchen"]),
  F("wall", "Porcelain wall tiles", "tile.grey-porcelain-wall", "Grey porcelain 300 × 600", 0.35, { kind: "tiles", color: "#A3A5A7", vary: 0.04, grout: "#8A8C8E", w: 600, h: 300, joint: 2 }, ["bathroom"]),
  F("wall", "Porcelain wall tiles", "wall.porcelain-marble", "Marble-effect porcelain 300 × 600", 0.2, { kind: "tiles", color: "#EEEDEA", vary: 0.02, grout: "#D4D2CE", w: 300, h: 600, joint: 2, veins: "#BFBDB9" }, ["bathroom"]),
  F("wall", "Decorative panels", "wall.panel-oak-slats", "Oak slat panels", 0.6, { kind: "panel", color: "#B48A5E", groove: 40, grooveColor: "#2E2620", slats: true }, ["other", "bedroom"]),
  F("wall", "Decorative panels", "wall.panel-tongue-groove", "White tongue and groove", 0.7, { kind: "panel", color: "#F2F1EC", groove: 100, grooveColor: "#CFCDC6" }),
  F("wall", "Bathroom wall panels", "wall.panel-white-marble", "White marble bathroom panels", 0.25, { kind: "stone", color: "#F0EFEC", vein: "#B9B7B2", sheet: 1000 }, ["bathroom"]),
  F("wall", "Bathroom wall panels", "wall.panel-grey-stone", "Grey stone bathroom panels", 0.35, { kind: "stone", color: "#8F8E8B", vein: "#6E6D6A", sheet: 1000 }, ["bathroom"]),

  // ---- Product surfaces with a pattern (plain colours come from the product generator)
  F("product", "Worktops", "worktop.oak", "Solid oak", 0.45, { kind: "planks", colors: ["#B08354", "#B98C5B", "#A77B4D", "#B58757"], plankW: 40, plankL: 1700, seam: "#9C744A" }),
  F("product", "Worktops", "worktop.white-quartz", "White quartz", 0.18, { kind: "quartz", color: "#EEECE8", fleck: "#C9C5BF", sparkle: false }),
  F("product", "Worktops", "worktop.black-granite", "Black granite", 0.22, { kind: "granite", base: "#202022", colors: ["#3A3A3D", "#55555A", "#141416", "#6B6A66"] }),
  F("product", "Worktops", "worktop.grey-concrete", "Concrete effect", 0.7, { kind: "vinyl", color: "#9B9995", mottle: "#8D8B87" }),
  F("product", "Fronts", "front.oak", "Oak effect", 0.55, { kind: "veneer", colors: ["#B88F62", "#C09868", "#B08759"], grain: "#8E6A45" }),
  F("product", "Fronts", "front.walnut", "Walnut effect", 0.5, { kind: "veneer", colors: ["#6F4E37", "#76533A", "#684832"], grain: "#4A3324" }),
  F("product", "Fronts", "carcass.oak", "Oak carcass", 0.6, { kind: "veneer", colors: ["#B88F62", "#BD9466"], grain: "#8E6A45" }),
];

export const finishByKey = new Map(FINISHES.map((f) => [f.key, f]));

/** Product details a real floor or wall product brings (from the shared product list or Shop). */
export interface SurfaceProduct {
  shopKey: string; name: string; retailer: string; code: string; url: string; category: string;
  widthMm: number; depthMm: number; heightMm: number; pricePence: number; finish?: string;
  spec: { kind?: string; uses?: string[]; surface?: Record<string, unknown> | null } | null;
}

/** The finish key a real floor or wall product is stored under in a design. */
export const productFinishKey = (shopKey: string) => `shop:${shopKey}`;

/** The finish key of a real worktop product (the same rule as the engine's `worktop::product_key`). */
export const worktopFinishKey = (retailer: string, code: string) => {
  const slug = (t: string) => t.replace(/[^A-Za-z0-9]/g, "").toLowerCase();
  return `worktop.p.${slug(retailer)}-${slug(code)}`;
};

/**
 * Makes real floor and wall products available as finishes: their pattern is drawn from the
 * product's own plank or tile size and colour. Safe to call more than once.
 */
export function registerProductFinishes(products: SurfaceProduct[]) {
  for (const p of products) {
    const tex = p.spec?.surface as unknown as (Tex & { roughness?: number }) | undefined;
    if (!tex || !("kind" in tex)) continue;
    // A worktop's surface: drawn on the base units' worktops, not offered for floors or walls.
    if (p.spec?.kind === "worktop") {
      const key = worktopFinishKey(p.retailer, p.code);
      if (finishByKey.has(key)) continue;
      const f: Finish = {
        key, name: p.name, group: "Worktops: real products", surface: "product", roughness: tex.roughness ?? 0.5, tex,
        product: { retailer: p.retailer, code: p.code, url: p.url, pricePence: p.pricePence, size: `${p.widthMm} × ${p.depthMm} × ${p.heightMm} mm` },
      };
      FINISHES.push(f);
      finishByKey.set(key, f);
      continue;
    }
    const key = productFinishKey(p.shopKey);
    if (finishByKey.has(key)) continue;
    const uses = (p.spec?.uses ?? ["floor"]).filter((u): u is "floor" | "wall" => u === "floor" || u === "wall");
    const glossy = /polish|gloss/i.test(`${p.finish ?? ""} ${p.name}`);
    const f: Finish = {
      // A ceiling-only paint is kept out of the floor and wall lists (but still drawn on the ceiling).
      key, name: p.name, group: `${p.category}: real products`, surface: uses[0] ?? (p.spec?.uses?.length ? "product" : "floor"), also: uses.slice(1),
      roughness: tex.roughness ?? (glossy ? 0.15 : tex.kind === "planks" || tex.kind === "herringbone" ? 0.55 : 0.4), tex,
      product: { retailer: p.retailer, code: p.code, url: p.url, pricePence: p.pricePence, size: `${p.widthMm} × ${p.depthMm} × ${p.heightMm} mm` },
    };
    FINISHES.push(f);
    finishByKey.set(key, f);
  }
}

// ---------------------------------------------------------------------------------------------
// Drawing the textures. Each texture is one repeat of the pattern, `size` millimetres square.

/** Repeatable random numbers so a finish always looks the same. */
function rng(seed: number) {
  let s = seed >>> 0 || 1;
  return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296);
}

function shade(hex: string, k: number): string {
  const c = new THREE.Color(hex);
  const hsl = { h: 0, s: 0, l: 0 };
  c.getHSL(hsl);
  c.setHSL(hsl.h, hsl.s, Math.max(0, Math.min(1, hsl.l * (1 + k))));
  return `#${c.getHexString()}`;
}

interface Drawn { color: HTMLCanvasElement; bump: HTMLCanvasElement | null; sizeMm: number }

const PX = 1024;

function canvas(): [HTMLCanvasElement, CanvasRenderingContext2D] {
  const c = document.createElement("canvas");
  c.width = PX;
  c.height = PX;
  return [c, c.getContext("2d") as CanvasRenderingContext2D];
}

function noise(g: CanvasRenderingContext2D, amount: number, r: () => number, dark = "#000", light = "#fff", n = 2600) {
  n = Math.round(n * (PX / 512) ** 2);
  for (let i = 0; i < n; i++) {
    g.globalAlpha = amount * r();
    g.fillStyle = r() > 0.5 ? dark : light;
    g.fillRect(r() * PX, r() * PX, 1 + r() * 2, 1 + r() * 2);
  }
  g.globalAlpha = 1;
}

/** Draws something four more times shifted by one repeat, so shapes crossing an edge carry on
 * across the join and the texture repeats without a visible seam. */
function wrapped(g: CanvasRenderingContext2D, paint: () => void) {
  for (const [dx, dy] of [[0, 0], [PX, 0], [-PX, 0], [0, PX], [0, -PX]]) {
    g.save();
    g.translate(dx, dy);
    paint();
    g.restore();
  }
}

/**
 * Wood grain in a board from (x, y), `len` long along x and `h` wide: fine fibre lines that
 * wander gently along the board, the odd "cathedral" arch of the growth rings and a rare small
 * knot, at the scale of real timber (`pxPerMm` canvas pixels per millimetre).
 */
function woodGrain(g: CanvasRenderingContext2D, x: number, y: number, len: number, h: number, base: string, r: () => number, pxPerMm: number, opts: { straight?: boolean; knots?: number; highlight?: string } = {}) {
  const lines = Math.max(8, Math.round(h / (pxPerMm * 1.4)));
  // Gentle light-to-dark across the board.
  const grad = g.createLinearGradient(0, y, 0, y + h);
  grad.addColorStop(0, shade(base, 0.04));
  grad.addColorStop(0.5, shade(base, -0.03));
  grad.addColorStop(1, shade(base, 0.03));
  g.fillStyle = grad;
  g.fillRect(x, y, len, h);
  const phase = r() * 10;
  for (let i = 0; i < lines; i++) {
    const gy = y + (i + r() * 0.8) * (h / lines);
    const dark = r() < 0.6;
    g.strokeStyle = shade(base, dark ? -0.16 - r() * 0.16 : 0.08 + r() * 0.08);
    g.globalAlpha = 0.3 + r() * 0.4;
    g.lineWidth = Math.max(0.6, pxPerMm * (0.2 + r() * 0.6));
    g.beginPath();
    const amp = h * 0.04 * (0.3 + r());
    const wl = len * (0.4 + r() * 0.6);
    for (let t = 0; t <= len; t += Math.max(4, len / 60)) {
      const yy = gy + Math.sin((t / wl) * Math.PI * 2 + phase + i * 0.15) * amp;
      if (t === 0) g.moveTo(x + t, yy); else g.lineTo(x + t, yy);
    }
    g.stroke();
  }
  // Pores: short dark dashes along the grain.
  g.fillStyle = shade(base, -0.3);
  for (let i = 0, n = Math.round((len * h) / 260); i < n; i++) {
    g.globalAlpha = 0.15 + r() * 0.2;
    g.fillRect(x + r() * len, y + r() * h, 2 + r() * 6, 0.8);
  }
  g.globalAlpha = 1;
  // Light streaks some decors have (e.g. grey highlights in a dark pine).
  if (opts.highlight) {
    for (let i = 0; i < 3; i++) {
      g.strokeStyle = opts.highlight;
      g.globalAlpha = 0.12 + r() * 0.1;
      g.lineWidth = Math.max(1, pxPerMm * (2 + r() * 4));
      g.beginPath();
      const gy = y + r() * h;
      g.moveTo(x, gy);
      g.lineTo(x + len, gy + (r() - 0.5) * h * 0.2);
      g.stroke();
    }
    g.globalAlpha = 1;
  }
  // Cathedral grain: nested arches pointing along the board (none on straight-grained decors).
  if (!opts.straight && r() < 0.55) {
    const cx = x + len * (0.25 + r() * 0.5);
    const cy = y + h * (0.3 + r() * 0.4);
    for (let k = 0; k < 6; k++) {
      const rx = len * (0.08 + k * 0.05);
      const ry = h * (0.12 + k * 0.07);
      g.strokeStyle = shade(base, -0.2);
      g.globalAlpha = 0.3;
      g.lineWidth = Math.max(0.7, pxPerMm * 0.5);
      g.beginPath();
      g.moveTo(cx - rx * 1.6, cy - ry);
      g.quadraticCurveTo(cx + rx, cy, cx - rx * 1.6, cy + ry);
      g.stroke();
    }
  }
  // A rare small knot (more on rustic decors).
  if (r() < 0.08 * (opts.knots ?? 1)) {
    const kx = x + len * (0.15 + r() * 0.7);
    const ky = y + h * (0.3 + r() * 0.4);
    const kr = Math.max(2, pxPerMm * (4 + r() * 6));
    const rg = g.createRadialGradient(kx, ky, 0, kx, ky, kr);
    rg.addColorStop(0, shade(base, -0.45));
    rg.addColorStop(0.6, shade(base, -0.25));
    rg.addColorStop(1, base);
    g.globalAlpha = 0.85;
    g.fillStyle = rg;
    g.beginPath();
    g.ellipse(kx, ky, kr * 1.6, kr, 0, 0, Math.PI * 2);
    g.fill();
  }
  g.globalAlpha = 1;
}

/**
 * Soft cloudy noise that repeats seamlessly: a few octaves of smoothed random values on a
 * 256 × 256 grid (values 0..1). `px`, `py` are the coarsest cell counts across and down (unequal
 * counts stretch the clouds into streaks).
 */
function fbm(r: () => number, px: number, py: number, octaves = 5): Float32Array {
  const N = 256;
  const out = new Float32Array(N * N);
  let amp = 1, total = 0;
  for (let o = 0; o < octaves; o++) {
    const cx = px << o, cy = py << o;
    const lat = new Float32Array(cx * cy).map(() => r());
    const sm = (t: number) => t * t * (3 - 2 * t);
    for (let j = 0; j < N; j++) {
      const fy = (j / N) * cy, y0 = Math.floor(fy), ty = sm(fy - y0), y1 = (y0 + 1) % cy;
      for (let i = 0; i < N; i++) {
        const fx = (i / N) * cx, x0 = Math.floor(fx), tx = sm(fx - x0), x1 = (x0 + 1) % cx;
        const a = lat[y0 * cx + x0], b = lat[y0 * cx + x1], c = lat[y1 * cx + x0], d = lat[y1 * cx + x1];
        out[j * N + i] += amp * (a + (b - a) * tx + (c - a) * ty + (a - b - c + d) * tx * ty);
      }
    }
    total += amp;
    amp *= 0.5;
  }
  for (let k = 0; k < out.length; k++) out[k] /= total;
  return out;
}

/** Paints `field` over the whole canvas, blending between the tones (dark to light). */
function cloud(g: CanvasRenderingContext2D, field: Float32Array, tones: string[], alpha = 1) {
  const N = 256;
  const small = document.createElement("canvas");
  small.width = small.height = N;
  const sg = small.getContext("2d") as CanvasRenderingContext2D;
  const img = sg.createImageData(N, N);
  // Canvas pixels are sRGB: take the tones' sRGB values (THREE.Color holds linear ones).
  const cols = tones.map((t) => { const c = new THREE.Color(t); const o = { r: 0, g: 0, b: 0 }; c.getRGB(o, THREE.SRGBColorSpace); return o; });
  // Stretch the field's contrast (sums of octaves bunch round the middle).
  let lo = 1, hi = 0;
  for (const v of field) { lo = Math.min(lo, v); hi = Math.max(hi, v); }
  for (let k = 0; k < N * N; k++) {
    const v = (field[k] - lo) / Math.max(1e-6, hi - lo);
    const f = v * (cols.length - 1);
    const i = Math.min(cols.length - 2, Math.floor(f));
    const t = f - i;
    const a = cols[i], b = cols[i + 1];
    img.data[k * 4] = (a.r + (b.r - a.r) * t) * 255;
    img.data[k * 4 + 1] = (a.g + (b.g - a.g) * t) * 255;
    img.data[k * 4 + 2] = (a.b + (b.b - a.b) * t) * 255;
    img.data[k * 4 + 3] = 255 * alpha;
  }
  sg.putImageData(img, 0, 0);
  g.imageSmoothingEnabled = true;
  g.imageSmoothingQuality = "high";
  g.drawImage(small, 0, 0, PX, PX);
}

/** Marble: a cloudy base and soft veins (a blurred halo under a fine, darker core) that branch. */
function marble(g: CanvasRenderingContext2D, base: string, vein: string, r: () => number, count: number, scale = 1) {
  g.fillStyle = base;
  g.fillRect(0, 0, PX, PX);
  // A soft, slightly drifting cloud in the stone's own tones.
  cloud(g, fbm(r, 3, 2, 5), [shade(base, -0.045), base, shade(base, 0.025)]);
  const paths: { pts: [number, number][]; w: number }[] = [];
  for (let i = 0; i < count; i++) {
    let x = r() * PX, y = r() * PX;
    let ang = -0.6 + (r() - 0.5) * 0.9;
    const pts: [number, number][] = [[x, y]];
    const steps = 8 + Math.floor(r() * 10);
    for (let k = 0; k < steps; k++) {
      ang += (r() - 0.5) * 0.7;
      const step = (40 + r() * 70) * scale;
      x += Math.cos(ang) * step;
      y += Math.sin(ang) * step;
      pts.push([x, y]);
    }
    paths.push({ pts, w: (0.6 + r() * 1.8) * scale });
    // A fine branch off the vein.
    if (r() < 0.35) {
      const at = pts[Math.floor(r() * pts.length)];
      let bx = at[0], by = at[1], ba = ang + (r() < 0.5 ? 1 : -1) * (0.6 + r() * 0.6);
      const bp: [number, number][] = [[bx, by]];
      for (let k = 0; k < 4; k++) { ba += (r() - 0.5) * 0.6; bx += Math.cos(ba) * 40 * scale; by += Math.sin(ba) * 40 * scale; bp.push([bx, by]); }
      paths.push({ pts: bp, w: 0.5 * scale });
    }
  }
  const stroke = (pts: [number, number][]) => {
    g.beginPath();
    g.moveTo(pts[0][0], pts[0][1]);
    for (let k = 1; k < pts.length - 1; k++) {
      const mx = (pts[k][0] + pts[k + 1][0]) / 2, my = (pts[k][1] + pts[k + 1][1]) / 2;
      g.quadraticCurveTo(pts[k][0], pts[k][1], mx, my);
    }
    g.stroke();
  };
  wrapped(g, () => {
    g.lineCap = "round";
    g.lineJoin = "round";
    for (const p of paths) {
      g.filter = "blur(5px)";
      g.strokeStyle = vein;
      g.globalAlpha = 0.2;
      g.lineWidth = p.w * 6;
      stroke(p.pts);
      g.filter = "none";
      g.globalAlpha = 0.5;
      g.lineWidth = p.w;
      g.strokeStyle = shade(vein, -0.15);
      stroke(p.pts);
    }
  });
  g.globalAlpha = 1;
  g.filter = "none";
}

function draw(f: Finish): Drawn {
  const t = f.tex;
  const r = rng([...f.key].reduce((a, ch) => (Math.imul(a, 31) + ch.charCodeAt(0)) >>> 0, 7));
  const [c, g] = canvas();
  let bump: HTMLCanvasElement | null = null;
  let size = 1000;
  if (t.kind === "paint") {
    g.fillStyle = t.color;
    g.fillRect(0, 0, PX, PX);
    noise(g, 0.035, r, "#000", "#fff", 4000);
    size = 600;
  } else if (t.kind === "stipple") {
    // A stippled (textured) ceiling: small raised blobs of the same paint, shown mostly by the light
    // catching them (a bump map), with a hint of shade in the colour.
    g.fillStyle = t.color;
    g.fillRect(0, 0, PX, PX);
    const [bc, bgc] = canvas();
    bgc.fillStyle = "#808080";
    bgc.fillRect(0, 0, PX, PX);
    const n = Math.round(9000 * (PX / 512) ** 2);
    for (let i = 0; i < n; i++) {
      const x = r() * PX, y = r() * PX, rad = 1 + r() * 3.2;
      bgc.globalAlpha = 0.35 + r() * 0.5;
      bgc.fillStyle = r() > 0.35 ? "#d8d8d8" : "#404040";
      bgc.beginPath();
      bgc.arc(x, y, rad, 0, Math.PI * 2);
      bgc.fill();
      if (r() > 0.7) {
        g.globalAlpha = 0.05;
        g.fillStyle = "#000";
        g.beginPath();
        g.arc(x + 1, y + 1, rad, 0, Math.PI * 2);
        g.fill();
      }
    }
    bgc.globalAlpha = 1;
    g.globalAlpha = 1;
    bump = bc;
    size = 400;
  } else if (t.kind === "planks") {
    // Planks in staggered rows; the repeat holds several rows so the pattern doesn't look tiled.
    // About 2.4 m square, so the repeat isn't noticeable across a room.
    const rows = Math.max(4, Math.round(2400 / t.plankW));
    size = rows * t.plankW;
    const s = PX / size;
    const [b, bg] = canvas();
    bg.fillStyle = "#fff";
    bg.fillRect(0, 0, PX, PX);
    for (let row = 0; row < rows; row++) {
      const y = row * t.plankW * s;
      const h = t.plankW * s;
      let x = -r() * t.plankL * s;
      while (x < PX) {
        const len = t.plankL * s * (0.7 + r() * 0.3);
        const base = shade(t.colors[Math.floor(r() * t.colors.length)], (r() - 0.5) * 0.06);
        woodGrain(g, x, y, len, h, base, r, s);
        // A fine bevel line at the plank's end.
        g.globalAlpha = 0.7;
        g.fillStyle = t.seam;
        g.fillRect(x, y, Math.max(1, s * 0.8), h);
        g.globalAlpha = 1;
        bg.fillStyle = "#555";
        bg.fillRect(x, y, Math.max(1.5, s * 1.2), h);
        x += len;
      }
      g.fillStyle = t.seam;
      g.globalAlpha = 0.7;
      g.fillRect(0, y, PX, Math.max(1, s * 0.8));
      g.globalAlpha = 1;
      bg.fillStyle = "#555";
      bg.fillRect(0, y, PX, Math.max(1.5, s * 1.2));
    }
    noise(g, 0.025, r);
    bump = b;
  } else if (t.kind === "herringbone") {
    // Blocks laid in a zigzag: each run steps diagonally by one block width, and runs repeat one
    // block length further on. The repeat is two block lengths square (block length is rounded
    // to a whole number of widths so the pattern joins up without a seam).
    const k = Math.max(2, Math.round(t.plankL / t.plankW));
    const W = t.plankW;
    const L = k * W;
    size = 2 * L;
    const s = PX / size;
    const [b, bg] = canvas();
    bg.fillStyle = "#fff";
    bg.fillRect(0, 0, PX, PX);
    // A block's colour depends only on where it sits in the repeat, so a block cut by the edge of
    // the texture has the same colour on both sides of the join.
    const wrap = (v: number) => ((Math.round(v) % size) + size) % size;
    const block = (x: number, y: number, w: number, h: number, along: boolean) => {
      const hsh = Math.abs(Math.sin(wrap(x) * 12.9898 + wrap(y) * 78.233 + (along ? 3.1 : 0)) * 43758.5453) % 1;
      const base = t.colors[Math.floor(hsh * t.colors.length)];
      g.fillStyle = base;
      g.fillRect(x * s, y * s, w * s, h * s);
      for (let i = 0; i < 4; i++) {
        g.strokeStyle = shade(base, (r() - 0.5) * 0.18);
        g.globalAlpha = 0.35;
        g.lineWidth = 1 + r();
        g.beginPath();
        if (along) {
          const gy = (y + r() * h) * s;
          g.moveTo(x * s, gy);
          g.lineTo((x + w) * s, gy + (r() - 0.5) * 3);
        } else {
          const gx = (x + r() * w) * s;
          g.moveTo(gx, y * s);
          g.lineTo(gx + (r() - 0.5) * 3, (y + h) * s);
        }
        g.stroke();
      }
      g.globalAlpha = 1;
      g.strokeStyle = t.seam;
      g.lineWidth = 1.2;
      g.strokeRect(x * s, y * s, w * s, h * s);
      bg.strokeStyle = "#555";
      bg.lineWidth = 1.5;
      bg.strokeRect(x * s, y * s, w * s, h * s);
    };
    for (let run = -4; run <= 4; run++) {
      for (let n = -4 * k; n <= 4 * k; n++) {
        const ox = -run * L + n * W;
        const oy = run * L + n * W;
        if (ox > size + L || oy > size + L || ox < -2 * L || oy < -2 * L) continue;
        block(ox, oy, L, W, true);
        block(ox, oy + W, W, L, false);
      }
    }
    noise(g, 0.04, r);
    bump = b;
  } else if (t.kind === "tiles") {
    // A repeat of whole tiles about a metre across.
    const cols = Math.max(1, Math.round(1000 / t.w));
    const rows = Math.max(1, Math.round(1000 / t.h));
    const rowsEven = t.bond === "brick" ? Math.max(2, rows + (rows % 2)) : rows;
    const wMm = cols * t.w;
    const hMm = rowsEven * t.h;
    size = Math.max(wMm, hMm);
    // Keep the texture square: scale the drawing so one repeat is `size` mm both ways.
    const sx = PX / wMm;
    const sy = PX / hMm;
    const [b, bg] = canvas();
    g.fillStyle = t.grout;
    g.fillRect(0, 0, PX, PX);
    bg.fillStyle = "#3a3a3a";
    bg.fillRect(0, 0, PX, PX);
    const j = Math.max(1, t.joint);
    // Marble-effect tiles: the veining runs across the tiles (drawn once, then cut by the grout).
    let marbleSheet: HTMLCanvasElement | null = null;
    if (t.veins) {
      const [mc, mg] = canvas();
      marble(mg, t.color, t.veins, r, 6, 0.8);
      marbleSheet = mc;
    }
    const bevel = Math.max(1, 1.5 * Math.min(sx, sy));
    for (let row = 0; row < rowsEven; row++) {
      const off = t.bond === "brick" && row % 2 ? t.w / 2 : 0;
      for (let col = -1; col <= cols; col++) {
        const x0 = (col * t.w + off + j / 2) * sx;
        const y0 = (row * t.h + j / 2) * sy;
        const w = (t.w - j) * sx;
        const h = (t.h - j) * sy;
        if (marbleSheet) {
          g.drawImage(marbleSheet, x0, y0, w, h, x0, y0, w, h);
          g.globalAlpha = 0.12;
          g.fillStyle = shade(t.color, (r() - 0.5) * t.vary * 4);
          g.fillRect(x0, y0, w, h);
          g.globalAlpha = 1;
        } else {
          // Each tile a touch different, with a soft sheen across its face.
          const tg = g.createLinearGradient(x0, y0, x0 + w, y0 + h);
          const tc = shade(t.color, (r() - 0.5) * t.vary * 2);
          tg.addColorStop(0, shade(tc, 0.02));
          tg.addColorStop(1, shade(tc, -0.02));
          g.fillStyle = tg;
          g.fillRect(x0, y0, w, h);
        }
        // Rounded (cushion) edge: a thin darker rim in colour, and a sloped edge in the relief.
        g.strokeStyle = shade(t.color, -0.12);
        g.globalAlpha = 0.35;
        g.lineWidth = 1;
        g.strokeRect(x0 + 0.5, y0 + 0.5, w - 1, h - 1);
        g.globalAlpha = 1;
        bg.fillStyle = "#b8b8b8";
        bg.fillRect(x0, y0, w, h);
        bg.fillStyle = "#ffffff";
        bg.fillRect(x0 + bevel, y0 + bevel, w - 2 * bevel, h - 2 * bevel);
      }
    }
    noise(g, 0.02, r);
    bump = b;
    // Non-square repeats: stretch is corrected by the material's repeat (see material()).
    (c as HTMLCanvasElement & { aspect?: [number, number] }).aspect = [wMm, hMm];
  } else if (t.kind === "carpet") {
    g.fillStyle = t.color;
    g.fillRect(0, 0, PX, PX);
    noise(g, 0.18, r, "#000", "#fff", 30000);
    size = 400;
    const [b, bg] = canvas();
    bg.fillStyle = "#888";
    bg.fillRect(0, 0, PX, PX);
    noise(bg, 0.5, r, "#000", "#fff", 30000);
    bump = b;
  } else if (t.kind === "vinyl") {
    // Soft, even mottling (sheet vinyl, concrete-effect prints), never blotches.
    g.fillStyle = t.color;
    g.fillRect(0, 0, PX, PX);
    cloud(g, fbm(r, 4, 4, 5), [shade(t.mottle, -0.02), t.color, shade(t.color, 0.03)]);
    noise(g, 0.04, r);
    size = 1500;
  } else if (t.kind === "concrete") {
    // Stone and concrete effects: broad soft clouds of the decor's tones (drawn out into streaks
    // on decors with a directional texture), then fine dark pores and specks.
    g.fillStyle = t.color;
    g.fillRect(0, 0, PX, PX);
    const tones = [...(Array.isArray(t.tones) && t.tones.length ? t.tones : [t.color])].sort((a, b) => new THREE.Color(a).getHSL({ h: 0, s: 0, l: 0 }).l - new THREE.Color(b).getHSL({ h: 0, s: 0, l: 0 }).l);
    cloud(g, t.streaks ? fbm(r, 2, 8, 5) : fbm(r, 3, 3, 6), [tones[0], t.color, tones[tones.length - 1]]);
    g.globalAlpha = 0.35;
    cloud(g, fbm(r, 12, 12, 3), [shade(t.color, -0.05), t.color, shade(t.color, 0.04)], 0.5);
    g.globalAlpha = 1;
    // Pores.
    for (let i = 0; i < 900; i++) {
      g.globalAlpha = 0.15 + r() * 0.35;
      g.fillStyle = t.fleck;
      const rad = 0.4 + r() * 1.3;
      g.beginPath();
      g.arc(r() * PX, r() * PX, rad, 0, Math.PI * 2);
      g.fill();
    }
    g.globalAlpha = 1;
    noise(g, 0.035, r, shade(t.color, -0.25), shade(t.color, 0.2), 6000);
    size = 1200;
  } else if (t.kind === "boards") {
    // A wood-effect print: long boards side by side, each running the whole repeat (worktops
    // are printed in lengths with no end joints), the joins between them only faintly visible.
    const rows = Math.max(6, Math.round(2400 / t.boardW));
    size = rows * t.boardW;
    const s = PX / size;
    for (let row = 0; row < rows; row++) {
      const y = row * t.boardW * s;
      const h = t.boardW * s * (0.85 + r() * 0.3);
      // Printed boards differ only gently in tone (a print, not a stack of real boards).
      const pick = new THREE.Color(t.colors[Math.floor(r() * t.colors.length)]).lerp(new THREE.Color(t.colors[0]), 0.55);
      const base = shade(`#${pick.getHexString()}`, (r() - 0.5) * 0.04);
      woodGrain(g, 0, y, PX, Math.max(h, t.boardW * s), base, r, s, { straight: t.straight, knots: t.knots, highlight: t.highlight });
      g.globalAlpha = 0.18;
      g.fillStyle = shade(base, -0.3);
      g.fillRect(0, y, PX, Math.max(0.6, s * 0.5));
      g.globalAlpha = 1;
    }
    noise(g, 0.02, r);
  } else if (t.kind === "staves") {
    // Solid block worktop: narrow staves, each made of shorter lengths finger-jointed end to end
    // (the zigzag joints show on the surface), neighbouring staves in clearly different tones.
    size = 1600;
    const s = PX / size;
    const rows = Math.round(size / t.staveW);
    const [b, bg] = canvas();
    bg.fillStyle = "#fff";
    bg.fillRect(0, 0, PX, PX);
    for (let row = 0; row < rows; row++) {
      const y = row * t.staveW * s;
      const h = t.staveW * s;
      let x = -r() * t.maxL * s;
      while (x < PX) {
        const len = (t.minL + r() * (t.maxL - t.minL)) * s;
        const base = shade(t.colors[Math.floor(r() * t.colors.length)], (r() - 0.5) * 0.12);
        woodGrain(g, x, y, len + 2, h, base, r, s, { straight: true });
        // Finger joint: interlocking teeth across the stave, 10 mm deep at a 6 mm pitch.
        const teeth = Math.max(2, Math.round(t.staveW / 6));
        g.strokeStyle = shade(base, -0.35);
        g.globalAlpha = 0.55;
        g.lineWidth = Math.max(0.6, s * 0.4);
        g.beginPath();
        for (let k = 0; k <= teeth; k++) {
          const yy = y + (k / teeth) * h;
          const xx = x + (k % 2 ? 10 * s : 0);
          if (k === 0) g.moveTo(xx, yy); else g.lineTo(xx, yy);
        }
        g.stroke();
        g.globalAlpha = 1;
        x += len;
      }
      g.globalAlpha = 0.35;
      g.fillStyle = shade(t.colors[0], -0.35);
      g.fillRect(0, y, PX, Math.max(0.6, s * 0.4));
      g.globalAlpha = 1;
      bg.fillStyle = "#c8c8c8";
      bg.fillRect(0, y, PX, Math.max(1, s * 0.6));
    }
    noise(g, 0.03, r);
    bump = b;
  } else if (t.kind === "chevron") {
    // Chevron: in each pair of columns the planks rise to the right, then fall, meeting on a
    // straight line in V shapes. Repeat: two pairs of columns wide, a whole number of planks high.
    const wc = t.plankL * Math.SQRT1_2;
    const pitch = t.plankW * Math.SQRT2;
    const wMm = 4 * wc;
    const n = Math.max(2, Math.round(wMm / pitch));
    const hMm = n * pitch;
    const sx = PX / wMm, sy = PX / hMm;
    g.fillStyle = t.colors[0];
    g.fillRect(0, 0, PX, PX);
    for (let col = 0; col < 4; col++) {
      const x0 = col * wc;
      const rise = col % 2 === 0 ? -1 : 1;
      for (let k = -2; k < n + 4; k++) {
        const y0 = k * pitch + (rise > 0 ? -wc : 0);
        const pts: [number, number][] = rise < 0
          ? [[x0, y0], [x0 + wc, y0 - wc], [x0 + wc, y0 - wc + pitch], [x0, y0 + pitch]]
          : [[x0, y0], [x0 + wc, y0 + wc], [x0 + wc, y0 + wc + pitch], [x0, y0 + pitch]];
        for (const dy of [0, hMm, -hMm]) {
          g.save();
          g.beginPath();
          pts.forEach(([px, py], i) => (i ? g.lineTo(px * sx, (py + dy) * sy) : g.moveTo(px * sx, (py + dy) * sy)));
          g.closePath();
          g.clip();
          const base = shade(t.colors[(k * 7 + col * 3 + 40) % t.colors.length], (((k * 13 + col * 5) % 7) - 3) * 0.012);
          g.translate(x0 * sx, (y0 + dy) * sy);
          g.scale(sx, sy);
          g.rotate(rise * Math.PI / 4);
          woodGrain(g, -20, -5, t.plankL + 40, pitch * Math.SQRT1_2 + 10, base, r, 1, { straight: true });
          g.restore();
          g.strokeStyle = shade(t.colors[0], -0.3);
          g.globalAlpha = 0.4;
          g.lineWidth = 1;
          g.beginPath();
          pts.forEach(([px, py], i) => (i ? g.lineTo(px * sx, (py + dy) * sy) : g.moveTo(px * sx, (py + dy) * sy)));
          g.closePath();
          g.stroke();
          g.globalAlpha = 1;
        }
      }
    }
    noise(g, 0.02, r);
    size = wMm;
    (c as HTMLCanvasElement & { aspect?: [number, number] }).aspect = [wMm, hMm];
  } else if (t.kind === "panel") {
    size = t.slats ? 600 : 1000;
    const pitch = t.slats ? 60 : t.groove;
    const s = PX / size;
    const [b, bg] = canvas();
    g.fillStyle = t.color;
    g.fillRect(0, 0, PX, PX);
    bg.fillStyle = "#fff";
    bg.fillRect(0, 0, PX, PX);
    for (let x = 0; x < size; x += pitch) {
      if (t.slats) {
        g.fillStyle = t.grooveColor;
        g.fillRect(x * s, 0, 18 * s, PX);
        g.fillStyle = shade(t.color, (r() - 0.5) * 0.15);
        g.fillRect((x + 18) * s, 0, (pitch - 18) * s, PX);
        bg.fillStyle = "#222";
        bg.fillRect(x * s, 0, 18 * s, PX);
      } else {
        g.fillStyle = t.grooveColor;
        g.fillRect(x * s, 0, 2.5, PX);
        bg.fillStyle = "#666";
        bg.fillRect(x * s, 0, 3, PX);
      }
    }
    noise(g, 0.03, r);
    bump = b;
  } else if (t.kind === "quartz") {
    // Engineered quartz: an even base with fine flecks (and a faint sparkle on some).
    g.fillStyle = t.color;
    g.fillRect(0, 0, PX, PX);
    noise(g, 0.06, r, shade(t.color, -0.2), shade(t.color, 0.1), 9000);
    noise(g, 0.25, r, t.fleck, t.fleck, t.sparkle ? 1200 : 600);
    if (t.sparkle) noise(g, 0.5, r, "#fff", "#fff", 500);
    size = 600;
  } else if (t.kind === "granite") {
    // Granite: coarse mixed crystals of a few colours on a dark base.
    g.fillStyle = t.base;
    g.fillRect(0, 0, PX, PX);
    for (let i = 0; i < 26000; i++) {
      g.globalAlpha = 0.3 + r() * 0.6;
      g.fillStyle = t.colors[Math.floor(r() * t.colors.length)];
      const sz = 1 + r() * 3.5;
      g.beginPath();
      g.ellipse(r() * PX, r() * PX, sz, sz * (0.5 + r() * 0.5), r() * Math.PI, 0, Math.PI * 2);
      g.fill();
    }
    g.globalAlpha = 1;
    size = 500;
  } else if (t.kind === "veneer") {
    // Wood veneer on doors and panels: straight grain running up the board.
    const s = PX / 600;
    size = 600;
    let x = 0;
    while (x < PX) {
      const wv = (90 + r() * 70) * s;
      const base = t.colors[Math.floor(r() * t.colors.length)];
      g.save();
      g.translate(x + wv, 0);
      g.rotate(Math.PI / 2);
      woodGrain(g, 0, 0, PX, wv, base, r, s);
      g.restore();
      x += wv;
    }
    noise(g, 0.02, r);
  } else {
    marble(g, t.color, t.vein, r, t.veins ?? 5, 1);
    size = t.sheet;
    // A sheet taller (or longer) than it is wide: one repeat is the whole sheet.
    if (t.sheetH) (c as HTMLCanvasElement & { aspect?: [number, number] }).aspect = [t.sheet, t.sheetH];
    // Wall panels show the joint between sheets; a stone-effect worktop is one length.
    if (t.sheet <= 1500) {
      const [b, bg] = canvas();
      bg.fillStyle = "#fff";
      bg.fillRect(0, 0, PX, PX);
      bg.fillStyle = "#555";
      bg.fillRect(0, 0, 3, PX);
      g.fillStyle = shade(t.color, -0.2);
      g.fillRect(0, 0, 2, PX);
      bump = b;
    }
  }
  return { color: c, bump, sizeMm: size };
}

const drawnCache = new Map<string, Drawn>();
function drawn(f: Finish): Drawn {
  let d = drawnCache.get(f.key);
  if (!d) { d = draw(f); drawnCache.set(f.key, d); }
  return d;
}

/** The drawn texture of a finish (one repeat) and its size in mm; for checks and previews. */
export function finishCanvas(key: string): { canvas: HTMLCanvasElement; sizeMm: number } | null {
  const f = finishByKey.get(key);
  if (!f) return null;
  const d = drawn(f);
  return { canvas: d.color, sizeMm: d.sizeMm };
}

/** A small picture of the finish for swatch buttons (data URL). */
const swatchCache = new Map<string, string>();
export function swatchImage(key: string): string | null {
  const f = finishByKey.get(key);
  if (!f) return null;
  const own = USER_TEXTURES.get(key);
  if (own) return own.url;
  let url = swatchCache.get(key);
  if (!url) {
    const d = drawn(f);
    const c = document.createElement("canvas");
    c.width = 96;
    c.height = 96;
    const g = c.getContext("2d") as CanvasRenderingContext2D;
    // Show about 600 mm of the surface so tiles and planks are recognisable.
    const part = Math.min(1, 600 / d.sizeMm) * PX;
    g.drawImage(d.color, 0, 0, part, part, 0, 0, 96, 96);
    url = c.toDataURL("image/png");
    swatchCache.set(key, url);
  }
  return url;
}

/**
 * Textures from the user's own images (a photo of a sample, or the maker's texture file), by finish
 * key, with the real size one image covers. They replace the drawn pattern for that product.
 */
const USER_TEXTURES = new Map<string, { img: HTMLImageElement; url: string; wMm: number; hMm: number }>();

/** Uses an image (data URL) as the texture of these finish keys, covering wMm × hMm. */
export function setUserTexture(keys: string[], url: string, wMm: number, hMm: number): Promise<void> {
  return new Promise((resolve) => {
    const img = new Image();
    img.onload = () => {
      for (const k of keys) {
        USER_TEXTURES.set(k, { img, url, wMm, hMm });
        textureCache.delete(k);
        swatchCache.delete(k);
      }
      resolve();
    };
    img.onerror = () => resolve();
    img.src = url;
  });
}

export function clearUserTexture(keys: string[]) {
  for (const k of keys) {
    USER_TEXTURES.delete(k);
    textureCache.delete(k);
    swatchCache.delete(k);
  }
}

/** The finish keys a product's surface can be stored under (floor/wall product, or worktop). */
export const productFinishKeys = (shopKey: string, retailer: string, code: string) => [productFinishKey(shopKey), worktopFinishKey(retailer, code)];

/** Textures are shared by every surface with the same finish (they are never disposed with a material). */
const textureCache = new Map<string, { map: THREE.Texture; bump: THREE.Texture | null }>();
function textures(f: Finish, anisotropy: number) {
  let t = textureCache.get(f.key);
  const own = USER_TEXTURES.get(f.key);
  if (!t && own) {
    const map = new THREE.Texture(own.img);
    map.needsUpdate = true;
    map.colorSpace = THREE.SRGBColorSpace;
    map.wrapS = map.wrapT = THREE.RepeatWrapping;
    map.repeat.set(1000 / own.wMm, 1000 / own.hMm);
    map.anisotropy = anisotropy;
    t = { map, bump: null };
    textureCache.set(f.key, t);
  }
  if (!t) {
    const d = drawn(f);
    const aspect = (d.color as HTMLCanvasElement & { aspect?: [number, number] }).aspect;
    const [wMm, hMm] = aspect ?? [d.sizeMm, d.sizeMm];
    const map = new THREE.CanvasTexture(d.color);
    map.colorSpace = THREE.SRGBColorSpace;
    map.wrapS = map.wrapT = THREE.RepeatWrapping;
    map.repeat.set(1000 / wMm, 1000 / hMm);
    map.anisotropy = anisotropy;
    let bump: THREE.Texture | null = null;
    if (d.bump) {
      bump = new THREE.CanvasTexture(d.bump);
      bump.wrapS = bump.wrapT = THREE.RepeatWrapping;
      bump.repeat.copy(map.repeat);
    }
    t = { map, bump };
    textureCache.set(f.key, t);
  }
  return t;
}

/** A new 3D material for a finish key, or null if the key isn't in the library. Texture coordinates are metres. */
export function finishMaterial(key: string, anisotropy: number): THREE.MeshStandardMaterial | null {
  const f = finishByKey.get(key);
  if (!f) return null;
  const t = textures(f, anisotropy);
  const m = new THREE.MeshStandardMaterial({ map: t.map, roughness: f.roughness, metalness: 0 });
  if (t.bump) {
    m.bumpMap = t.bump;
    m.bumpScale = f.tex.kind === "carpet" ? 0.6 : 1.4;
  }
  return m;
}
