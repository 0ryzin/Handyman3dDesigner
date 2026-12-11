import * as THREE from "three";

/**
 * The finish library: floors and wall finishes the user can pick, each with a picture swatch and a
 * 3D material. Textures are drawn here (no image files are copied from anywhere), sized in real
 * millimetres so a 600 mm tile looks 600 mm in the room. The engine stores only the finish key.
 */

type Tex =
  | { kind: "paint"; color: string }
  | { kind: "planks"; colors: string[]; plankW: number; plankL: number; seam: string }
  | { kind: "herringbone"; colors: string[]; plankW: number; plankL: number; seam: string }
  | { kind: "tiles"; color: string; vary: number; grout: string; w: number; h: number; joint: number; bond?: "stack" | "brick"; veins?: string }
  | { kind: "carpet"; color: string }
  | { kind: "vinyl"; color: string; mottle: string }
  | { kind: "panel"; color: string; groove: number; grooveColor: string; slats?: boolean }
  | { kind: "stone"; color: string; vein: string; sheet: number };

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
  F("product", "Worktops", "worktop.oak", "Solid oak", 0.45, { kind: "planks", colors: ["#B08354", "#B98C5B", "#A77B4D", "#B58757"], plankW: 45, plankL: 900, seam: "#8A6440" }),
  F("product", "Worktops", "worktop.white-quartz", "White quartz", 0.2, { kind: "vinyl", color: "#EEECE8", mottle: "#E2DFDA" }),
  F("product", "Worktops", "worktop.black-granite", "Black granite", 0.25, { kind: "carpet", color: "#2A2A2C" }),
  F("product", "Worktops", "worktop.grey-concrete", "Concrete effect", 0.7, { kind: "vinyl", color: "#9B9995", mottle: "#8D8B87" }),
  F("product", "Fronts", "front.oak", "Oak effect", 0.55, { kind: "planks", colors: ["#B88F62", "#C09868", "#B08759"], plankW: 120, plankL: 2400, seam: "#B88F62" }),
];

export const finishByKey = new Map(FINISHES.map((f) => [f.key, f]));

/** Product details a real floor or wall product brings (from the shared product list or Shop). */
export interface SurfaceProduct {
  shopKey: string; name: string; retailer: string; code: string; url: string; category: string;
  widthMm: number; depthMm: number; heightMm: number; pricePence: number; finish?: string;
  spec: { uses?: string[]; surface?: Record<string, unknown> | null } | null;
}

/** The finish key a real floor or wall product is stored under in a design. */
export const productFinishKey = (shopKey: string) => `shop:${shopKey}`;

/**
 * Makes real floor and wall products available as finishes: their pattern is drawn from the
 * product's own plank or tile size and colour. Safe to call more than once.
 */
export function registerProductFinishes(products: SurfaceProduct[]) {
  for (const p of products) {
    const tex = p.spec?.surface as unknown as Tex | undefined;
    if (!tex || !("kind" in tex)) continue;
    const key = productFinishKey(p.shopKey);
    if (finishByKey.has(key)) continue;
    const uses = (p.spec?.uses ?? ["floor"]).filter((u): u is "floor" | "wall" => u === "floor" || u === "wall");
    const glossy = /polish|gloss/i.test(`${p.finish ?? ""} ${p.name}`);
    const f: Finish = {
      key, name: p.name, group: `${p.category}: real products`, surface: uses[0] ?? "floor", also: uses.slice(1),
      roughness: glossy ? 0.15 : tex.kind === "planks" || tex.kind === "herringbone" ? 0.55 : 0.4, tex,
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

const PX = 512;

function canvas(): [HTMLCanvasElement, CanvasRenderingContext2D] {
  const c = document.createElement("canvas");
  c.width = PX;
  c.height = PX;
  return [c, c.getContext("2d") as CanvasRenderingContext2D];
}

function noise(g: CanvasRenderingContext2D, amount: number, r: () => number, dark = "#000", light = "#fff", n = 2600) {
  for (let i = 0; i < n; i++) {
    g.globalAlpha = amount * r();
    g.fillStyle = r() > 0.5 ? dark : light;
    g.fillRect(r() * PX, r() * PX, 1 + r() * 2, 1 + r() * 2);
  }
  g.globalAlpha = 1;
}

function veins(g: CanvasRenderingContext2D, color: string, r: () => number, count: number, width = 1.5) {
  g.strokeStyle = color;
  for (let i = 0; i < count; i++) {
    g.globalAlpha = 0.25 + r() * 0.45;
    g.lineWidth = width * (0.5 + r());
    g.beginPath();
    let x = r() * PX;
    let y = r() * PX;
    g.moveTo(x, y);
    for (let k = 0; k < 14; k++) {
      x += (r() - 0.3) * 70;
      y += (r() - 0.5) * 50;
      g.lineTo(x, y);
    }
    g.stroke();
  }
  g.globalAlpha = 1;
}

function draw(f: Finish): Drawn {
  const t = f.tex;
  const r = rng([...f.key].reduce((a, ch) => a * 31 + ch.charCodeAt(0), 7));
  const [c, g] = canvas();
  let bump: HTMLCanvasElement | null = null;
  let size = 1000;
  if (t.kind === "paint") {
    g.fillStyle = t.color;
    g.fillRect(0, 0, PX, PX);
    noise(g, 0.035, r, "#000", "#fff", 4000);
    size = 600;
  } else if (t.kind === "planks") {
    // Planks in staggered rows; the repeat holds several rows so the pattern doesn't look tiled.
    const rows = Math.max(4, Math.round(1200 / t.plankW));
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
        const base = t.colors[Math.floor(r() * t.colors.length)];
        g.fillStyle = base;
        g.fillRect(x, y, len, h);
        // grain
        for (let k = 0; k < 9; k++) {
          g.strokeStyle = shade(base, (r() - 0.5) * 0.18);
          g.globalAlpha = 0.35;
          g.lineWidth = 1 + r() * 1.5;
          g.beginPath();
          const gy = y + r() * h;
          g.moveTo(x, gy);
          g.bezierCurveTo(x + len * 0.3, gy + (r() - 0.5) * 6, x + len * 0.7, gy + (r() - 0.5) * 6, x + len, gy + (r() - 0.5) * 4);
          g.stroke();
        }
        g.globalAlpha = 1;
        g.fillStyle = t.seam;
        g.fillRect(x, y, 1.2, h);
        bg.fillStyle = "#555";
        bg.fillRect(x, y, 1.5, h);
        x += len;
      }
      g.fillStyle = t.seam;
      g.globalAlpha = 0.8;
      g.fillRect(0, y, PX, 1.2);
      g.globalAlpha = 1;
      bg.fillStyle = "#555";
      bg.fillRect(0, y, PX, 1.5);
    }
    noise(g, 0.04, r);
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
    for (let row = 0; row < rowsEven; row++) {
      const off = t.bond === "brick" && row % 2 ? t.w / 2 : 0;
      for (let col = -1; col <= cols; col++) {
        const x0 = (col * t.w + off + j / 2) * sx;
        const y0 = (row * t.h + j / 2) * sy;
        const w = (t.w - j) * sx;
        const h = (t.h - j) * sy;
        g.fillStyle = shade(t.color, (r() - 0.5) * t.vary * 2);
        g.fillRect(x0, y0, w, h);
        bg.fillStyle = "#ffffff";
        bg.fillRect(x0, y0, w, h);
      }
    }
    if (t.veins) veins(g, t.veins, r, 10);
    noise(g, 0.03, r);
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
    g.fillStyle = t.color;
    g.fillRect(0, 0, PX, PX);
    for (let i = 0; i < 60; i++) {
      g.globalAlpha = 0.08 + r() * 0.1;
      g.fillStyle = t.mottle;
      g.beginPath();
      g.arc(r() * PX, r() * PX, 10 + r() * 60, 0, Math.PI * 2);
      g.fill();
    }
    g.globalAlpha = 1;
    noise(g, 0.05, r);
    size = 1500;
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
  } else {
    g.fillStyle = t.color;
    g.fillRect(0, 0, PX, PX);
    veins(g, t.vein, r, 16, 2.2);
    veins(g, shade(t.vein, 0.2), r, 20, 0.8);
    size = t.sheet;
    const [b, bg] = canvas();
    bg.fillStyle = "#fff";
    bg.fillRect(0, 0, PX, PX);
    bg.fillStyle = "#555";
    bg.fillRect(0, 0, 3, PX);
    g.fillStyle = shade(t.color, -0.2);
    g.fillRect(0, 0, 2, PX);
    bump = b;
  }
  return { color: c, bump, sizeMm: size };
}

const drawnCache = new Map<string, Drawn>();
function drawn(f: Finish): Drawn {
  let d = drawnCache.get(f.key);
  if (!d) { d = draw(f); drawnCache.set(f.key, d); }
  return d;
}

/** A small picture of the finish for swatch buttons (data URL). */
const swatchCache = new Map<string, string>();
export function swatchImage(key: string): string | null {
  const f = finishByKey.get(key);
  if (!f) return null;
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

/** Textures are shared by every surface with the same finish (they are never disposed with a material). */
const textureCache = new Map<string, { map: THREE.Texture; bump: THREE.Texture | null }>();
function textures(f: Finish, anisotropy: number) {
  let t = textureCache.get(f.key);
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
