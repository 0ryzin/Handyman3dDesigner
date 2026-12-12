import { Outline } from "../api";

/** One measurement the user types for a shape, in plain words. */
export interface Field { key: string; label: string; hint: string }

export interface Layout {
  kind: Exclude<Outline["kind"], "walls">;
  name: string;
  blurb: string;
  fields: Field[];
  /** Sensible starting values (mm). */
  defaults: Record<string, number>;
  /** Small outline for the picture tile, in a 0–100 box (y down). */
  icon: string;
}

/** One simple room: two wall lengths. Equal lengths make a square; it is stored as a rectangle either way. */
export const SIMPLE: Layout[] = [
  {
    kind: "rectangle", name: "Simple room", blurb: "Four walls with square corners.",
    fields: [
      { key: "widthMm", label: "Wall A", hint: "The front wall, along the bottom of the plan" },
      { key: "depthMm", label: "Wall B", hint: "The side wall, up the right of the plan. Same as wall A for a square room." },
    ],
    defaults: { widthMm: 3000, depthMm: 3000 }, icon: "10,25 90,25 90,80 10,80",
  },
];

export const READY_MADE: Layout[] = [
  {
    kind: "lShape", name: "L-shaped room", blurb: "A room with one corner taken out, like many kitchen-diners.",
    fields: [
      { key: "widthMm", label: "Overall width", hint: "Along the front wall (wall A), the full width" },
      { key: "depthMm", label: "Overall length", hint: "Down the left-hand wall, the full length" },
      { key: "cutWidthMm", label: "Width of the missing corner", hint: "Measured along the back" },
      { key: "cutDepthMm", label: "Depth of the missing corner", hint: "Measured down the right-hand side" },
    ],
    defaults: { widthMm: 5000, depthMm: 4000, cutWidthMm: 2000, cutDepthMm: 1500 },
    icon: "10,10 55,10 55,40 90,40 90,90 10,90",
  },
  {
    kind: "chimneyBreast", name: "Chimney breast", blurb: "A rectangle with a section sticking out of the back wall.",
    fields: [
      { key: "widthMm", label: "Width", hint: "Along the front wall (wall A)" },
      { key: "depthMm", label: "Length", hint: "Front wall to back wall, beside the chimney breast" },
      { key: "featureWidthMm", label: "Chimney breast width", hint: "How wide it is" },
      { key: "featureDepthMm", label: "How far it sticks out", hint: "From the back wall into the room" },
      { key: "offsetMm", label: "Distance from the left wall", hint: "Along the back wall to the chimney breast" },
    ],
    defaults: { widthMm: 4000, depthMm: 3500, featureWidthMm: 1200, featureDepthMm: 400, offsetMm: 1400 },
    icon: "10,15 38,15 38,30 62,30 62,15 90,15 90,85 10,85",
  },
  {
    kind: "recess", name: "Alcove or recess", blurb: "A rectangle with an alcove set back into the back wall.",
    fields: [
      { key: "widthMm", label: "Width", hint: "Along the front wall (wall A)" },
      { key: "depthMm", label: "Length", hint: "Front wall to back wall, not counting the alcove" },
      { key: "featureWidthMm", label: "Alcove width", hint: "How wide the alcove is" },
      { key: "featureDepthMm", label: "Alcove depth", hint: "How far back it goes" },
      { key: "offsetMm", label: "Distance from the left wall", hint: "Along the back wall to the alcove" },
    ],
    defaults: { widthMm: 4000, depthMm: 3000, featureWidthMm: 1000, featureDepthMm: 600, offsetMm: 1500 },
    icon: "10,25 38,25 38,10 62,10 62,25 90,25 90,85 10,85",
  },
  {
    kind: "angledCorner", name: "Angled corner", blurb: "A rectangle with the back right-hand corner cut across at an angle.",
    fields: [
      { key: "widthMm", label: "Width", hint: "Along the front wall (wall A)" },
      { key: "depthMm", label: "Length", hint: "Down the left-hand wall" },
      { key: "cutBackMm", label: "Angled wall: distance along the back", hint: "From the right-hand side to where the angle starts" },
      { key: "cutSideMm", label: "Angled wall: distance down the side", hint: "From the back to where the angle ends" },
    ],
    defaults: { widthMm: 4000, depthMm: 3500, cutBackMm: 1000, cutSideMm: 1000 },
    icon: "10,15 65,15 90,40 90,85 10,85",
  },
];

export function outlineFrom(layout: Layout, values: Record<string, number>): Outline {
  return { kind: layout.kind, ...values } as Outline;
}

/** Older projects may have been made as a "square"; it is shown with one length field. */
const SQUARE: Layout = {
  kind: "square", name: "Square room", blurb: "", fields: [{ key: "sideMm", label: "Wall length", hint: "" }], defaults: { sideMm: 3000 }, icon: "",
};

export function findLayout(kind: string): Layout | undefined {
  return [...SIMPLE, ...READY_MADE, SQUARE].find((l) => l.kind === kind);
}

export const CEILING_DEFAULT = 2400;
export const WALL_DEFAULT = 100;

/** Wall colours and floors offered in the first build (names come from the material library). */
export const WALL_COLOURS = [
  { key: "paint.warm-white", name: "Warm white", swatch: "#F2EEE6" },
  { key: "paint.ceiling-white", name: "Brilliant white", swatch: "#FAFAF8" },
  { key: "paint.sage-green", name: "Sage green", swatch: "#9DAF94" },
  { key: "paint.navy", name: "Deep navy", swatch: "#24324A" },
  { key: "tile.white-gloss", name: "White gloss tiles", swatch: "#F4F6F7" },
  { key: "tile.grey-porcelain", name: "Grey porcelain tiles", swatch: "#9A9C9E" },
];
export const FLOORS = [
  { key: "floor.oak-natural", name: "Natural oak", swatch: "#B88B5A" },
  { key: "floor.grey-vinyl", name: "Grey vinyl", swatch: "#8E9092" },
  { key: "tile.grey-porcelain", name: "Grey porcelain tiles", swatch: "#9A9C9E" },
  { key: "tile.white-gloss", name: "White tiles", swatch: "#EEF0F1" },
];
