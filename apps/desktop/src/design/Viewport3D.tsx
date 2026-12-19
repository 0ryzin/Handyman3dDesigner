import { forwardRef, useEffect, useImperativeHandle, useRef } from "react";
import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { RoomEnvironment } from "three/addons/environments/RoomEnvironment.js";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { EffectComposer } from "three/addons/postprocessing/EffectComposer.js";
import { RenderPass } from "three/addons/postprocessing/RenderPass.js";
import { GTAOPass } from "three/addons/postprocessing/GTAOPass.js";
import { OutputPass } from "three/addons/postprocessing/OutputPass.js";
import { finishMaterial } from "./finishes";
import { spansAgainstWalls } from "./PanelPlacer";
import { addMirrors, disposeMirrors } from "./mirror";
import { ItemView, ProductConfig, RoomView, SceneView } from "../api";
import { disposeGroup, meshesFrom, productMaterial } from "./ProductPreview3D";
import { footprintDepth, frame as itemFrame, pointIn, snapItem, Snap } from "./products";

export type WallMode = "auto" | "up" | "see-through";
export type NavMode = "turn" | "slide";
/** Standard suits ordinary laptops; High adds soft shading in corners and sharper shadows. */
export type Quality = "standard" | "high";
/** A door/window being dragged: along its wall (distance from the right-hand corner) or up/down (windows). */
export type OpeningDrag = { kind: "along"; fromRightMm: number } | { kind: "height"; sillMm: number };
type Look = "full" | "cut" | "ghost";
export type Picked = { kind: "wall"; index: number } | { kind: "opening"; label: string } | { kind: "item"; id: string } | { kind: "panel"; id: string } | null;
/** A product being put into the room: it follows the pointer until the user clicks. */
export interface Placing { config: ProductConfig; preview: SceneView; rot: number }

export interface ViewportHandle {
  /** Bird's-eye view straight down onto the room. */
  top(): void;
  /** Back to a view of the whole room. */
  fit(): void;
  /** Turn the view a quarter round. */
  turn(dir: 1 | -1): void;
  /**
   * Final render of the current view at `width` × `height` pixels (real 4K is 3840 × 2160), not a
   * scaled-up screenshot: drawn at that size with 4096-pixel shadows and soft corner shading, and
   * `samples` slightly shifted passes averaged for smooth edges. Reports progress (0–1) and stops
   * (returning null) as soon as `cancelled()` is true. Returns a PNG data URL.
   */
  finalRender(width: number, height: number, samples: number, onProgress: (f: number) => void, cancelled: () => boolean, view?: RenderView): Promise<string | null>;
}

const SELECT = new THREE.Color("#568F72");
/** Height (m) a cut-away wall is cut down to, so you can still see where it is. */
const CUT = 0.3;
const SEE_THROUGH = 0.16;

interface Item { mesh: THREE.Mesh; wall: number | null; opening: string | null; item: string | null; panel: string | null; part: string; material: THREE.MeshStandardMaterial; glass: boolean; look: Look }

/** Plan millimetres (y up) → scene metres (y up, plan y becomes −z). */
/** Final render camera: an automatic eye-level shot, or the view as set up in the designer. */
/** Final render views: the best eye-level view, the eye-level view from the second-best corner,
 * a high three-quarter overview, a plan from above, or the view on screen. */
export type RenderView = "eye" | "eye2" | "eye3" | "eye4" | "doorway" | "overview" | "plan" | "current";
/** Recent frame timings (time spent drawing, draw calls, triangles), for the "Show smoothness" readout. */
export const framePerf = {
  times: [] as number[],
  calls: 0,
  tris: 0,
  push(ms: number, calls: number, tris: number) {
    this.times.push(ms);
    if (this.times.length > 120) this.times.shift();
    this.calls = calls;
    this.tris = tris;
  },
};
const toScene = (p: [number, number], h = 0) => new THREE.Vector3(p[0] / 1000, h, -p[1] / 1000);

/**
 * The 3D room. Draws the meshes the Rust engine built, with automatic wall cutaway (walls between
 * the camera and the room fade so the inside is always visible), orbit/pan/zoom, Top and Fit views,
 * and click-to-select for walls, doors and windows. Nothing technical (edges, wireframes, handles)
 * is drawn; the selected item is tinted.
 */
export const Viewport3D = forwardRef<ViewportHandle, {
  scene: SceneView;
  room: RoomView;
  wallMode: WallMode;
  selected: Picked;
  onPick: (p: Picked) => void;
  navMode: NavMode;
  quality: Quality;
  onDragOpening: (label: string, change: OpeningDrag, done: boolean) => void;
  items: ItemView[];
  /** Geometry of the selected product (for dragging it). */
  itemPreview: SceneView | null;
  placing: Placing | null;
  onPlace: (s: Snap) => void;
  onMoveItem: (id: string, s: Snap) => void;
  onTurnItem: (id: string, by: number) => void;
  onTurnPlacing: () => void;
  onCancelPlacing: () => void;
  /** Placing wall panels: a click on a wall puts a panel there (mm along the wall, mm up). */
  panelPlacing?: boolean;
  onPlacePanel?: (wall: number, alongMm: number, upMm: number) => void;
}>(function Viewport3D({ scene, room, wallMode, selected, onPick, navMode, quality, onDragOpening, items: placed, itemPreview, placing, onPlace, onMoveItem, onTurnItem, onTurnPlacing, onCancelPlacing, panelPlacing, onPlacePanel }, ref) {
  const host = useRef<HTMLDivElement>(null);
  const handles = useRef<HTMLDivElement>(null);
  const readout = useRef<HTMLDivElement>(null);
  const ctx = useRef<{
    renderer: THREE.WebGLRenderer;
    camera: THREE.PerspectiveCamera;
    controls: OrbitControls;
    world: THREE.Scene;
    group: THREE.Group;
    items: Item[];
    /** Low solid walls shown in place of walls that are cut away (no clipping, no cut faces). */
    caps: Map<number, THREE.Mesh>;
    render: () => void;
    animate: (pos: THREE.Vector3, target: THREE.Vector3) => void;
    sun: THREE.DirectionalLight;
    /** False until the camera has been placed for the first room shown in this renderer. */
    fitted: boolean;
    showGhost: (preview: SceneView, config: ProductConfig, rot: number, moving: string | null) => void;
    clearGhost: () => void;
    applyWallVisibility: () => void;
    /** Skirting boards and soft floor shading along the walls (rebuilt with the room). */
    extras: THREE.Group;
    lamp: THREE.PointLight;
    composer: EffectComposer | null;
    gtao: GTAOPass | null;
    /** Pixel ratios: full quality, and the lower one used while the camera moves. */
    res?: { full: number; low: number };
    dispose: () => void;
  } | null>(null);
  const props = useRef({ room, wallMode, selected, onPick, onDragOpening, placed, placing, onPlace, onMoveItem, itemPreview, panelPlacing, onPlacePanel });
  props.current = { room, wallMode, selected, onPick, onDragOpening, placed, placing, onPlace, onMoveItem, itemPreview, panelPlacing, onPlacePanel };
  const itemHandles = useRef<HTMLDivElement>(null);
  /** The ghost shown while placing or moving a product, and where it would go. */
  const ghostRef = useRef<{ group: THREE.Group; config: ProductConfig; rot: number; moving: string | null; snap: Snap | null; bad?: boolean } | null>(null);
  const dragRef = useRef<null | {
    label: string; mode: "along" | "height"; wall: number; s0: number; width: number; len: number;
    u0: number; v0: number; sill0: number; height: number; ceiling: number; last: OpeningDrag | null;
  }>(null);

  // ---- One-time set-up: renderer, camera, lights, controls, picking.
  useEffect(() => {
    const el = host.current;
    if (!el) return;
    const renderer = new THREE.WebGLRenderer({ antialias: true, powerPreference: "default" });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.5));
    renderer.outputColorSpace = THREE.SRGBColorSpace;
    renderer.toneMapping = THREE.NeutralToneMapping;
    renderer.toneMappingExposure = 0.9;
    renderer.localClippingEnabled = true;
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    // The sun doesn't move with the camera, so its shadows are drawn again only when the room
    // changes (a wall cut away, a product moved), not on every frame while turning the view.
    renderer.shadowMap.autoUpdate = false;
    renderer.shadowMap.needsUpdate = true;
    el.appendChild(renderer.domElement);
    renderer.domElement.className = "viewport-canvas";

    const world = new THREE.Scene();
    world.background = new THREE.Color("#E9EDF2");
    const pmrem = new THREE.PMREMGenerator(renderer);
    const envTex = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
    world.environment = envTex;
    world.environmentIntensity = 0.55;

    const hemi = new THREE.HemisphereLight("#ffffff", "#cfc6b8", 0.85);
    world.add(hemi);
    // A soft fill from the other side so walls facing away from the sun aren't grey.
    const fill = new THREE.DirectionalLight("#eef3ff", 0.7);
    fill.position.set(20, 25, -20);
    world.add(fill);
    const sun = new THREE.DirectionalLight("#fff6e8", 1.7);
    sun.castShadow = true;
    sun.shadow.mapSize.set(1536, 1536);
    sun.shadow.bias = -0.0004;
    sun.shadow.normalBias = 0.02;
    world.add(sun, sun.target);

    // A soft ground around the room so it doesn't float in space.
    const ground = new THREE.Mesh(new THREE.CircleGeometry(60, 48), new THREE.MeshStandardMaterial({ color: "#DDE3EA", roughness: 1 }));
    ground.rotation.x = -Math.PI / 2;
    ground.position.y = -0.002;
    ground.receiveShadow = true;
    world.add(ground);

    const camera = new THREE.PerspectiveCamera(45, 1, 0.05, 200);
    const ray = new THREE.Raycaster();
    const controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.dampingFactor = 0.12;
    controls.maxPolarAngle = Math.PI * 0.495; // never look up from under the floor
    controls.minDistance = 0.8;
    controls.maxDistance = 40;
    controls.screenSpacePanning = true;
    controls.zoomToCursor = true;

    const group = new THREE.Group();
    world.add(group);
    const extras = new THREE.Group();
    world.add(extras);
    // A warm ceiling light inside the room, so walls get gentle variation instead of flat colour.
    const lamp = new THREE.PointLight("#ffe9cf", 6, 0, 2);
    world.add(lamp);

    const perf = framePerf;
    (window as unknown as { __h3dViewport?: unknown }).__h3dViewport = { renderer, camera, controls, perf, render: () => { if (!frame) frame = requestAnimationFrame(loop); } };
    let frame = 0;
    let lastFrame = 0;
    let anim: { from: [THREE.Vector3, THREE.Vector3]; to: [THREE.Vector3, THREE.Vector3]; t0: number } | null = null;
    const loop = () => {
      frame = 0;
      if (anim) {
        const k = Math.min(1, (performance.now() - anim.t0) / 450);
        const e = k < 0.5 ? 2 * k * k : 1 - Math.pow(-2 * k + 2, 2) / 2;
        camera.position.lerpVectors(anim.from[0], anim.to[0], e);
        controls.target.lerpVectors(anim.from[1], anim.to[1], e);
        if (k >= 1) anim = null;
      }
      const moving = controls.update();
      applyWallVisibility();
      const cc = ctx.current;
      // Frame budget: while the camera moves, draw at a lower resolution and without the corner
      // shading so turning the room stays smooth on integrated graphics; the full-quality frame is
      // drawn as soon as it stops.
      const busy = !!anim || moving;
      const res = cc?.res;
      if (res) {
        const want = busy ? res.low : res.full;
        if (Math.abs(renderer.getPixelRatio() - want) > 1e-3) {
          renderer.setPixelRatio(want);
          const el2 = renderer.domElement.parentElement;
          renderer.setSize(el2?.clientWidth || 1, el2?.clientHeight || 1, false);
          cc?.composer?.setPixelRatio(want);
        }
      }
      if (cc?.composer && !busy) cc.composer.render();
      else renderer.render(world, camera);
      // While the view moves, the time from one picture to the next is how smooth it feels.
      const now = performance.now();
      if (busy && lastFrame > 0 && now - lastFrame < 1000) perf.push(now - lastFrame, renderer.info.render.calls, renderer.info.render.triangles);
      lastFrame = busy ? now : 0;
      placeHandles();
      placeItemHandles();
      if (anim || moving) frame = requestAnimationFrame(loop);
    };
    const render = () => { if (!frame) frame = requestAnimationFrame(loop); };
    controls.addEventListener("change", render);
    const animate = (pos: THREE.Vector3, target: THREE.Vector3) => {
      anim = { from: [camera.position.clone(), controls.target.clone()], to: [pos, target], t0: performance.now() };
      render();
    };

    // Which walls to fade: with "auto", any wall whose outside faces the camera.
    function applyWallVisibility() {
      const c = ctx.current;
      if (!c) return;
      const { room: r, wallMode: mode, selected: sel } = props.current;
      const faded = new Set<number>();
      r.walls.forEach((w, i) => {
        if (mode === "see-through") { faded.add(i); return; }
        if (mode === "up") return;
        const mid = toScene([(w.start[0] + w.end[0]) / 2, (w.start[1] + w.end[1]) / 2]);
        const out = new THREE.Vector3(w.outward[0], 0, -w.outward[1]);
        const toCam = camera.position.clone().sub(mid);
        toCam.y = 0;
        if (toCam.dot(out) > 0.05) faded.add(i);
      });
      // Wall cupboards, mirrors and other things hung high on a cut-down wall would float with their
      // backs to the camera: they're hidden with the wall (things standing on the floor stay).
      const onCutWall = new Set<string>();
      if (mode === "auto") {
        for (const p of props.current.placed) {
          if ((p.config.elevationMm || 0) >= 900 && spansAgainstWalls(r, p).some(([wi]) => faded.has(wi))) onCutWall.add(p.id);
        }
      }
      const openDoors = new Set(r.openings.filter((o) => o.openDegrees > 0).map((o) => o.label));
      for (const it of c.items) {
        // The selected door/window, and the leaf of an open door, stay whole even when their wall is cut down.
        const keep = it.item != null || it.opening != null && ((sel?.kind === "opening" && sel.label === it.opening) || (openDoors.has(it.opening) && it.part.startsWith("leaf")));
        const hidden = (it.wall != null && faded.has(it.wall) && !keep) || (it.item != null && onCutWall.has(it.item) && !(sel?.kind === "item" && sel.id === it.item));
        const look: Look = !hidden ? "full" : mode === "see-through" ? "ghost" : "cut";
        const m = it.material;
        const isSel = sel != null && ((sel.kind === "wall" && it.wall === sel.index && it.opening == null && it.item == null && it.panel == null) || (sel.kind === "opening" && it.opening === sel.label) || (sel.kind === "item" && it.item === sel.id) || (sel.kind === "panel" && it.panel === sel.id));
        if (look !== it.look) {
          it.look = look;
          // Glass keeps its own see-through-ness (clear, frosted, privacy…) when its wall is shown.
          const base = (m.userData.baseOpacity ??= m.opacity) as number;
          const opacity = it.glass ? (look === "full" ? base : 0.08) : look === "ghost" ? SEE_THROUGH : 1;
          m.opacity = opacity;
          m.transparent = opacity < 1;
          m.depthWrite = opacity >= 1;
          m.needsUpdate = true;
          // Cut-away walls are swapped for real low walls (see the stubs below), so nothing is clipped.
          it.mesh.visible = look !== "cut" && !(ghostRef.current?.moving && it.item === ghostRef.current.moving);
          it.mesh.castShadow = look === "full" && !it.glass;
          renderer.shadowMap.needsUpdate = true;
        }
        m.emissive.copy(isSel ? SELECT : BLACK);
        m.emissiveIntensity = isSel ? 0.6 : 0;
      }
      c.caps.forEach((cap, i) => {
        cap.visible = mode === "auto" && faded.has(i);
        const capMat = cap.material as THREE.MeshStandardMaterial;
        const isSel = sel?.kind === "wall" && sel.index === i;
        capMat.emissive.copy(isSel ? SELECT : BLACK);
        capMat.emissiveIntensity = isSel ? 0.6 : 0;
      });
    }

    /** World position (scene metres) of the middle of a door/window, just inside the room. */
    function openingCentre(label: string): THREE.Vector3 | null {
      const r = props.current.room;
      const o = r.openings.find((x) => x.label === label);
      if (!o || !o.span) return null;
      const w = r.walls[o.wall];
      if (!w) return null;
      const len = Math.hypot(w.end[0] - w.start[0], w.end[1] - w.start[1]) || 1;
      const u = (o.span[0] + o.span[1]) / 2;
      const px = w.start[0] + ((w.end[0] - w.start[0]) / len) * u - w.outward[0] * 40;
      const py = w.start[1] + ((w.end[1] - w.start[1]) / len) * u - w.outward[1] * 40;
      const h = o.kind === "window" || o.kind === "fixedWindow" ? o.sillMm + o.heightMm / 2 : Math.min(1000, o.heightMm / 2);
      return toScene([px, py], h / 1000);
    }

    /** Keeps the move handles next to the selected door or window. */
    function placeHandles() {
      const el = handles.current;
      if (!el) return;
      const sel = props.current.selected;
      const c = sel?.kind === "opening" ? openingCentre(sel.label) : null;
      if (!c) { el.style.display = "none"; return; }
      const p = c.clone().project(camera);
      if (p.z > 1) { el.style.display = "none"; return; }
      const rect = renderer.domElement.getBoundingClientRect();
      el.style.display = "flex";
      el.style.left = `${((p.x + 1) / 2) * rect.width}px`;
      el.style.top = `${((1 - p.y) / 2) * rect.height}px`;
    }

    /** Where the pointer meets the plane of a wall: (mm along the wall from its start corner, mm above the floor). */
    function onWall(e: PointerEvent, wallIndex: number): [number, number] | null {
      const w = props.current.room.walls[wallIndex];
      if (!w) return null;
      const rect = renderer.domElement.getBoundingClientRect();
      const ndc = new THREE.Vector2(((e.clientX - rect.left) / rect.width) * 2 - 1, -((e.clientY - rect.top) / rect.height) * 2 + 1);
      ray.setFromCamera(ndc, camera);
      const normal = new THREE.Vector3(w.outward[0], 0, -w.outward[1]).normalize();
      const plane = new THREE.Plane().setFromNormalAndCoplanarPoint(normal, toScene(w.start));
      const hit = ray.ray.intersectPlane(plane, new THREE.Vector3());
      if (!hit) return null;
      const len = Math.hypot(w.end[0] - w.start[0], w.end[1] - w.start[1]) || 1;
      const px = hit.x * 1000 - w.start[0];
      const py = -hit.z * 1000 - w.start[1];
      return [(px * (w.end[0] - w.start[0]) + py * (w.end[1] - w.start[1])) / len, hit.y * 1000];
    }

    function startDrag(e: PointerEvent, label: string, mode: "along" | "height") {
      const r = props.current.room;
      const o = r.openings.find((x) => x.label === label);
      if (!o || !o.span) return false;
      const w = r.walls[o.wall];
      const at = onWall(e, o.wall);
      if (!w || !at) return false;
      dragRef.current = {
        label, mode, wall: o.wall, s0: o.span[0], width: o.span[1] - o.span[0], len: w.lengthMm,
        u0: at[0], v0: at[1], sill0: o.sillMm, height: o.heightMm, ceiling: r.ceilingMm, last: null,
      };
      controls.enabled = false;
      host.current?.classList.add("dragging");
      window.addEventListener("pointermove", onDragMove);
      window.addEventListener("pointerup", onDragEnd, { once: true });
      return true;
    }
    function onDragMove(e: PointerEvent) {
      const d = dragRef.current;
      if (!d) return;
      const at = onWall(e, d.wall);
      if (!at) return;
      let change: OpeningDrag;
      let text: string;
      if (d.mode === "along") {
        const s = Math.round(Math.max(0, Math.min(d.len - d.width, d.s0 + at[0] - d.u0)));
        change = { kind: "along", fromRightMm: s };
        text = `${Math.round(d.len - s - d.width).toLocaleString("en-GB")} mm from the left corner · ${s.toLocaleString("en-GB")} mm from the right`;
      } else {
        const sill = Math.round(Math.max(0, Math.min(d.ceiling - d.height, d.sill0 + at[1] - d.v0)) / 5) * 5;
        change = { kind: "height", sillMm: sill };
        text = `${sill.toLocaleString("en-GB")} mm above the floor`;
      }
      d.last = change;
      if (readout.current) {
        readout.current.textContent = text;
        readout.current.style.display = "block";
      }
      props.current.onDragOpening(d.label, change, false);
    }
    function onDragEnd() {
      const d = dragRef.current;
      window.removeEventListener("pointermove", onDragMove);
      dragRef.current = null;
      controls.enabled = true;
      host.current?.classList.remove("dragging");
      if (readout.current) readout.current.style.display = "none";
      if (d?.last) props.current.onDragOpening(d.label, d.last, true);
    }
    // Pressing on the selected door/window itself starts moving it along its wall (before the camera sees the press).
    const onCaptureDown = (e: PointerEvent) => {
      const sel = props.current.selected;
      const c = ctx.current;
      if (e.button !== 0 || !c || props.current.placing) return;
      if ((e.target as HTMLElement).closest?.("[data-handle], [data-item-move], .vp-item-handles")) return;
      if (sel?.kind === "item") {
        const rect0 = renderer.domElement.getBoundingClientRect();
        ray.setFromCamera(new THREE.Vector2(((e.clientX - rect0.left) / rect0.width) * 2 - 1, -((e.clientY - rect0.top) / rect0.height) * 2 + 1), camera);
        const mine = c.items.filter((i) => i.item === sel.id).map((i) => i.mesh);
        if (mine.length && ray.intersectObjects(mine, false).length && startItemMove(e, sel.id)) {
          e.stopPropagation();
          e.preventDefault();
        }
        return;
      }
      if (sel?.kind !== "opening") return;
      const rect = renderer.domElement.getBoundingClientRect();
      const ndc = new THREE.Vector2(((e.clientX - rect.left) / rect.width) * 2 - 1, -((e.clientY - rect.top) / rect.height) * 2 + 1);
      ray.setFromCamera(ndc, camera);
      const mine = c.items.filter((i) => i.opening === sel.label && i.look === "full").map((i) => i.mesh);
      if (mine.length && ray.intersectObjects(mine, false).length && startDrag(e, sel.label, "along")) {
        e.stopPropagation();
        e.preventDefault();
      }
    };
    el.addEventListener("pointerdown", onCaptureDown, { capture: true });
    const onHandleDown = (e: PointerEvent) => {
      const t = (e.target as HTMLElement).closest("[data-handle]") as HTMLElement | null;
      const sel = props.current.selected;
      if (!t || sel?.kind !== "opening") return;
      e.preventDefault();
      e.stopPropagation();
      startDrag(e, sel.label, t.dataset.handle === "height" ? "height" : "along");
    };
    handles.current?.addEventListener("pointerdown", onHandleDown);

    /** Keeps the product's Move / Turn buttons above the selected product. */
    function placeItemHandles() {
      const el = itemHandles.current;
      if (!el) return;
      const sel = props.current.selected;
      const it = sel?.kind === "item" && !ghostRef.current ? props.current.placed.find((x) => x.id === sel.id) : null;
      if (!it) { el.style.display = "none"; return; }
      const top = (it.config.elevationMm + it.config.heightMm + (it.config.worktop ? 38 : 0)) / 1000 + 0.12;
      const p = toScene([it.xMm, it.yMm], top).project(camera);
      if (p.z > 1) { el.style.display = "none"; return; }
      const rect = renderer.domElement.getBoundingClientRect();
      el.style.display = "flex";
      el.style.left = `${((p.x + 1) / 2) * rect.width}px`;
      el.style.top = `${((1 - p.y) / 2) * rect.height}px`;
    }

    /** Pointer → floor point in plan millimetres. */
    function floorPoint(clientX: number, clientY: number): [number, number] | null {
      const rect = renderer.domElement.getBoundingClientRect();
      const ndc = new THREE.Vector2(((clientX - rect.left) / rect.width) * 2 - 1, -((clientY - rect.top) / rect.height) * 2 + 1);
      ray.setFromCamera(ndc, camera);
      const hit = ray.ray.intersectPlane(new THREE.Plane(new THREE.Vector3(0, 1, 0), 0), new THREE.Vector3());
      // Pointing at a wall means "against this wall", not the floor behind it.
      const c = ctx.current;
      if (c) {
        const walls = c.items.filter((i) => i.wall != null && i.item == null && i.look === "full").map((i) => i.mesh);
        const w = ray.intersectObjects(walls, false)[0];
        if (w && (!hit || w.distance < ray.ray.origin.distanceTo(hit))) return [w.point.x * 1000, -w.point.z * 1000];
      }
      return hit ? [hit.x * 1000, -hit.z * 1000] : null;
    }

    /** Moves the ghost to where the product would go for this pointer position (snapping to walls). */
    function moveGhost(clientX: number, clientY: number) {
      const gh = ghostRef.current;
      if (!gh) return;
      const p = floorPoint(clientX, clientY);
      if (!p) return;
      const s = snapItem(p, gh.config, gh.rot, props.current.room, props.current.placed, gh.moving);
      gh.snap = s;
      gh.group.visible = true;
      // Raised or lowered when it lines up with a neighbour (e.g. levelled legs, wall units' tops).
      const lift = s.patch ? ((s.patch.elevationMm ?? gh.config.elevationMm) - gh.config.elevationMm + ((s.patch.heightMm ?? gh.config.heightMm) - gh.config.heightMm)) / 1000 : 0;
      gh.group.position.set(s.x / 1000, lift, -s.y / 1000);
      gh.group.rotation.y = (s.rot * Math.PI) / 180;
      // Red if it obviously can't stand there (outside the room); the engine makes the final check.
      // Checked 1 mm inside its outline (as the engine does), so a unit pushed flush against a wall
      // isn't refused because its back corners lie exactly on the wall line.
      const fr = itemFrame(s.x, s.y, s.rot, Math.max(1, gh.config.widthMm - 2), Math.max(1, footprintDepth(gh.config) - 2));
      const bad = fr.corners.some((q) => !pointIn(q, props.current.room.corners));
      gh.bad = bad;
      gh.group.traverse((o) => {
        const m = (o as THREE.Mesh).material as THREE.MeshStandardMaterial | undefined;
        if (m?.emissive) { m.emissive.set(bad ? "#C0392B" : "#568F72"); m.emissiveIntensity = 0.35; }
        if ((o as THREE.LineSegments).isLineSegments) ((o as THREE.LineSegments).material as THREE.LineBasicMaterial).color.set(bad ? "#C0392B" : "#3F7A5C");
      });
      if (readout.current) {
        readout.current.textContent = bad ? "It won't fit here" : s.wall ? `✓ Snapped flush to wall ${s.wall}${s.note ? ` · ${s.note}` : ""} · click to put it here` : s.note ? `✓ ${s.note[0].toUpperCase()}${s.note.slice(1)} · click to put it here` : "Click to put it here";
        readout.current.style.display = "block";
      }
      render();
    }
    function showGhost(preview: SceneView, config: ProductConfig, rot: number, moving: string | null) {
      clearGhost();
      const group = meshesFrom(preview, 4, 0.82);
      // A green outline round the whole unit, so a pale cabinet still stands out against a pale wall
      // while it's being placed (red when it can't go there). Only shown while placing or moving.
      const bb = new THREE.Box3().setFromObject(group);
      if (!bb.isEmpty()) {
        const size = bb.getSize(new THREE.Vector3()), mid = bb.getCenter(new THREE.Vector3());
        const edges = new THREE.LineSegments(new THREE.EdgesGeometry(new THREE.BoxGeometry(size.x + 0.006, size.y + 0.006, size.z + 0.006)), new THREE.LineBasicMaterial({ color: "#3F7A5C", transparent: true, opacity: 0.95 }));
        edges.position.copy(mid);
        edges.renderOrder = 5;
        group.add(edges);
      }
      group.visible = false;
      world.add(group);
      ghostRef.current = { group, config, rot, moving, snap: null };
      const c = ctx.current;
      if (moving && c) for (const it of c.items) if (it.item === moving) it.mesh.visible = false;
      renderer.shadowMap.needsUpdate = true;
    }
    function clearGhost() {
      const gh = ghostRef.current;
      if (!gh) return;
      world.remove(gh.group);
      disposeGroup(gh.group);
      ghostRef.current = null;
      const c = ctx.current;
      if (c) for (const it of c.items) it.mesh.visible = true;
      renderer.shadowMap.needsUpdate = true;
      if (readout.current) readout.current.style.display = "none";
      render();
    }

    // Moving a placed product: press on it (or its Move button) and drag; letting go puts it there.
    function startItemMove(e: PointerEvent, id: string) {
      const it = props.current.placed.find((x) => x.id === id);
      const pv = props.current.itemPreview;
      if (!it || !pv) return false;
      showGhost(pv, it.config, it.rotationDeg, id);
      controls.enabled = false;
      host.current?.classList.add("dragging");
      moveGhost(e.clientX, e.clientY);
      const move = (ev: PointerEvent) => moveGhost(ev.clientX, ev.clientY);
      const up = () => {
        window.removeEventListener("pointermove", move);
        controls.enabled = true;
        host.current?.classList.remove("dragging");
        const snap = ghostRef.current?.bad ? null : ghostRef.current?.snap;
        clearGhost();
        if (snap && (Math.abs(snap.x - it.xMm) > 1 || Math.abs(snap.y - it.yMm) > 1 || Math.abs(snap.rot - it.rotationDeg) > 0.5)) {
          props.current.onMoveItem(id, snap);
        }
      };
      window.addEventListener("pointermove", move);
      window.addEventListener("pointerup", up, { once: true });
      return true;
    }
    const onItemHandleDown = (e: PointerEvent) => {
      const t = (e.target as HTMLElement).closest("[data-item-move]") as HTMLElement | null;
      const sel = props.current.selected;
      if (!t || sel?.kind !== "item") return;
      e.preventDefault();
      e.stopPropagation();
      startItemMove(e, sel.id);
    };
    itemHandles.current?.addEventListener("pointerdown", onItemHandleDown);

    // Placing a new product: the ghost follows the pointer; a click (not a drag) puts it down.
    const onPlaceMove = (e: PointerEvent) => { if (props.current.placing && ghostRef.current && !ghostRef.current.moving) moveGhost(e.clientX, e.clientY); };
    renderer.domElement.addEventListener("pointermove", onPlaceMove);
    // Dragging a product in from the library.
    const onDragOver = (e: DragEvent) => {
      if (!e.dataTransfer?.types.includes("application/x-h3d-product")) return;
      e.preventDefault();
      e.dataTransfer.dropEffect = "copy";
      if (ghostRef.current) moveGhost(e.clientX, e.clientY);
    };
    const onDrop = (e: DragEvent) => {
      if (!e.dataTransfer?.types.includes("application/x-h3d-product")) return;
      e.preventDefault();
      if (ghostRef.current) moveGhost(e.clientX, e.clientY);
      const snap = ghostRef.current?.snap;
      if (snap && !ghostRef.current?.bad) props.current.onPlace(snap);
    };
    el.addEventListener("dragover", onDragOver);
    el.addEventListener("drop", onDrop);
    const onDragLeave = (e: DragEvent) => {
      if (e.target === el || e.target === renderer.domElement) {
        if (ghostRef.current) ghostRef.current.group.visible = false;
        if (readout.current) readout.current.style.display = "none";
        render();
      }
    };
    el.addEventListener("dragleave", onDragLeave);

    // Picking: a click (not a drag) selects the nearest wall, door or window that isn't faded.
    let down: { x: number; y: number } | null = null;
    const onDown = (e: PointerEvent) => { down = { x: e.clientX, y: e.clientY }; };
    const onUp = (e: PointerEvent) => {
      if (!down || dragRef.current || Math.hypot(e.clientX - down.x, e.clientY - down.y) > 5 || e.button !== 0) { down = null; return; }
      down = null;
      const c = ctx.current;
      if (!c) return;
      if (props.current.placing) {
        if (ghostRef.current) moveGhost(e.clientX, e.clientY);
        const snap = ghostRef.current?.snap;
        if (snap && !ghostRef.current?.bad) props.current.onPlace(snap);
        return;
      }
      const rect = renderer.domElement.getBoundingClientRect();
      const ndc = new THREE.Vector2(((e.clientX - rect.left) / rect.width) * 2 - 1, -((e.clientY - rect.top) / rect.height) * 2 + 1);
      ray.setFromCamera(ndc, camera);
      const targets = c.items.filter((i) => i.look === "full" || (i.look !== "ghost" && i.mesh.visible && !i.glass)).map((i) => i.mesh);
      // A cut-down wall is clicked on its low stub.
      const stubs = Array.from(c.caps.entries());
      const hits = ray.intersectObjects([...targets, ...stubs.map(([, m]) => m).filter((m) => m.visible)], false);
      const first = hits[0];
      const stub = first && stubs.find(([, m]) => m === first.object);
      if (stub) { props.current.onPick({ kind: "wall", index: stub[0] }); return; }
      const hit = first;
      const it = hit && c.items.find((i) => i.mesh === hit.object);
      // Placing wall panels: the click puts one where it landed on a wall (or on panels already there).
      if (props.current.panelPlacing && it && it.wall != null && it.item == null && it.opening == null) {
        const at = onWall(e, it.wall);
        if (at) props.current.onPlacePanel?.(it.wall, at[0], at[1]);
        return;
      }
      if (!it) props.current.onPick(null);
      else if (it.item) props.current.onPick({ kind: "item", id: it.item });
      else if (it.panel) props.current.onPick({ kind: "panel", id: it.panel });
      else if (it.opening) props.current.onPick({ kind: "opening", label: it.opening });
      else if (it.wall != null) props.current.onPick({ kind: "wall", index: it.wall });
      else props.current.onPick(null);
    };
    renderer.domElement.addEventListener("pointerdown", onDown);
    renderer.domElement.addEventListener("pointerup", onUp);

    const resize = () => {
      const w = el.clientWidth || 1;
      const h = el.clientHeight || 1;
      renderer.setSize(w, h, false);
      ctx.current?.composer?.setSize(w, h);
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      render();
    };
    const ro = new ResizeObserver(resize);
    ro.observe(el);

    ctx.current = {
      renderer, camera, controls, world, group, items: [], caps: new Map(), render, animate, sun, fitted: false, extras, lamp, composer: null, gtao: null, showGhost, clearGhost, applyWallVisibility,
      dispose: () => {
        cancelAnimationFrame(frame);
        ro.disconnect();
        controls.dispose();
        renderer.domElement.removeEventListener("pointerdown", onDown);
        renderer.domElement.removeEventListener("pointerup", onUp);
        el.removeEventListener("pointerdown", onCaptureDown, { capture: true });
        el.removeEventListener("dragover", onDragOver);
        el.removeEventListener("drop", onDrop);
        el.removeEventListener("dragleave", onDragLeave);
        renderer.domElement.removeEventListener("pointermove", onPlaceMove);
        window.removeEventListener("pointermove", onDragMove);
        envTex.dispose();
        pmrem.dispose();
        renderer.dispose();
        el.removeChild(renderer.domElement);
      },
    };
    resize();
    return () => { ctx.current?.dispose(); ctx.current = null; };
  }, []);

  // ---- Room meshes, rebuilt whenever the engine sends a new scene.
  useEffect(() => {
    const c = ctx.current;
    if (!c) return;
    disposeMirrors(liveMirrors.current);
    liveMirrors.current = [];
    for (const it of c.items) { it.mesh.geometry.dispose(); it.material.dispose(); }
    c.group.clear();
    const aniso = Math.min(8, c.renderer.capabilities.getMaxAnisotropy());
    const wallIndexById = new Map(room.walls.map((w) => [w.id, w.index]));
    const openingById = new Map(room.openings.filter((o) => o.id != null).map((o) => [o.id as number, o]));
    const items: Item[] = [];
    // Meshes are merged per owner (a product, door/window or wall) and material, so a room is drawn
    // in a few dozen draw calls instead of hundreds (every screw and hinge was its own mesh). Mirrors
    // stay separate: each needs its own reflection plane in the final render.
    type Bucket = { geoms: THREE.BufferGeometry[]; def: (typeof scene.materials)[number] | undefined; key: string; wall: number | null; opening: string | null; item: string | null; panel: string | null; part: string; glass: boolean; realMaterial: boolean; uv: boolean };
    const buckets = new Map<string, Bucket>();
    let solo = 0;
    for (const m of scene.meshes) {
      // The ceiling is left off so the room can be seen from above (it would hide everything).
      if (m.id.endsWith(":ceiling")) continue;
      const parts = m.id.split(":");
      let wall: number | null = null;
      let opening: string | null = null;
      const item: string | null = parts[0] === "item" ? parts[1] : null;
      const panel: string | null = parts[0] === "panel" ? parts[1] : null;
      const part = parts[2] === "part" ? parts.slice(3).join(":") : parts[2] ?? "";
      if (parts[0] === "wall") wall = wallIndexById.get(Number(parts[1])) ?? null;
      // Placed wall panels ("panel:<area>:<wall id>:…") fade with their wall.
      if (panel) wall = wallIndexById.get(Number(parts[2])) ?? null;
      if (parts[0] === "opening") {
        const o = openingById.get(Number(parts[1]));
        if (o) { opening = o.label; wall = o.wall; }
      }
      const def = scene.materials[m.material];
      const glass = !!def && (def.transmission > 0.5 || def.key.startsWith("glass"));
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.Float32BufferAttribute(m.positions, 3));
      g.setAttribute("normal", new THREE.Float32BufferAttribute(m.normals, 3));
      const uv = !!(m.uvs && m.uvs.length);
      if (uv) g.setAttribute("uv", new THREE.Float32BufferAttribute(m.uvs, 2));
      g.setIndex(m.indices);
      // Products get real-world materials (ceramic, chrome, glass…); the room keeps its own.
      const realMaterial = parts[0] === "item" || (!!def && /^(glass|metal|front|sanitary)\./.test(def.key));
      const leaf = part.startsWith("leaf");
      const mirror = def?.key === "glass.mirror";
      const key = mirror ? `solo${solo++}` : `${parts[0]}:${parts[1]}|${m.material}|${leaf ? "leaf" : ""}|${uv ? "uv" : ""}`;
      const b = buckets.get(key);
      if (b) b.geoms.push(g);
      else buckets.set(key, { geoms: [g], def, key: def?.key ?? "", wall, opening, item, panel, part: leaf ? "leaf" : part, glass, realMaterial, uv });
    }
    for (const b of buckets.values()) {
      const g = b.geoms.length === 1 ? b.geoms[0] : (mergeGeometries(b.geoms) ?? b.geoms[0]);
      if (b.geoms.length > 1) for (const x of b.geoms) if (x !== g) x.dispose();
      g.computeBoundingSphere();
      const def = b.def;
      // Floors and wall finishes from the library get drawn textures; everything else uses the engine's colours.
      const lib = def && !b.glass && b.uv ? finishMaterial(def.key, aniso) : null;
      const mat = lib ?? (b.realMaterial ? productMaterial(def) : null) ?? new THREE.MeshStandardMaterial({
        color: def ? new THREE.Color().setRGB(def.color[0], def.color[1], def.color[2], THREE.LinearSRGBColorSpace) : new THREE.Color("#cccccc"),
        roughness: def?.roughness ?? 0.8,
        metalness: def?.metalness ?? 0,
        transparent: b.glass,
        opacity: b.glass ? 0.28 : 1,
        depthWrite: !b.glass,
        side: THREE.FrontSide,
      });
      const mesh = new THREE.Mesh(g, mat);
      mesh.castShadow = !b.glass;
      mesh.receiveShadow = true;
      c.group.add(mesh);
      if (b.wall != null && b.item == null && b.panel == null) mesh.userData.roomWall = true;
      mesh.userData.matKey = b.key;
      items.push({ mesh, wall: b.wall, opening: b.opening, item: b.item, panel: b.panel, part: b.part, material: mat, glass: b.glass, look: "full" });
    }
    c.items = items;

    // A flat top for each wall at the cut height (used only while the wall is cut away).
    for (const cap of c.caps.values()) { cap.geometry.dispose(); (cap.material as THREE.Material).dispose(); }
    c.caps.clear();
    for (const w of room.walls) {
      const t = w.thicknessMm || 100;
      const len = Math.hypot(w.end[0] - w.start[0], w.end[1] - w.start[1]) || 1;
      const u: [number, number] = [(w.end[0] - w.start[0]) / len, (w.end[1] - w.start[1]) / len];
      // Leave doorways open: the top only covers the parts of the wall between floor-level openings.
      const gaps = room.openings
        .filter((o) => o.wall === w.index && o.span && (o.kind === "door" || o.kind === "doubleDoor" || o.kind === "opening"))
        .map((o) => o.span as [number, number])
        .sort((a, b) => a[0] - b[0]);
      const pieces: [number, number][] = [];
      let from = 0;
      for (const [a, b] of gaps) { if (a > from) pieces.push([from, a]); from = Math.max(from, b); }
      if (from < len) pieces.push([from, len]);
      const geoms: THREE.BufferGeometry[] = [];
      for (const [a, b] of pieces) {
        const p0: [number, number] = [w.start[0] + u[0] * a, w.start[1] + u[1] * a];
        const p1: [number, number] = [w.start[0] + u[0] * b, w.start[1] + u[1] * b];
        const pts: [number, number][] = [p0, p1, [p1[0] + w.outward[0] * t, p1[1] + w.outward[1] * t], [p0[0] + w.outward[0] * t, p0[1] + w.outward[1] * t]];
        const g = new THREE.ExtrudeGeometry(new THREE.Shape(pts.map((p) => new THREE.Vector2(p[0] / 1000, p[1] / 1000))), { depth: CUT, bevelEnabled: false });
        // Drawn in plan (x, y) and raised CUT metres: plan y → scene −z, height → scene y.
        g.rotateX(-Math.PI / 2);
        geoms.push(g);
      }
      if (geoms.length === 0) continue;
      const g = geoms.length === 1 ? geoms[0] : mergeGeometries(geoms);
      const capMesh = new THREE.Mesh(g, new THREE.MeshStandardMaterial({ color: "#EAE3D8", roughness: 0.9 }));
      capMesh.visible = false;
      capMesh.receiveShadow = true;
      c.group.add(capMesh);
      c.caps.set(w.index, capMesh);
    }

    buildExtras(c.extras, room);

    // Light and shadow sized to the room.
    const box = new THREE.Box3().setFromObject(c.group);
    const size = box.getSize(new THREE.Vector3());
    const centre = box.getCenter(new THREE.Vector3());
    const r = Math.max(size.x, size.z, 2);
    c.sun.position.set(centre.x - r * 0.3, Math.max(size.y, 2.4) * 4 + r, centre.z + r * 0.55);
    c.sun.target.position.copy(centre);
    const sc = c.sun.shadow.camera;
    sc.left = -r; sc.right = r; sc.top = r; sc.bottom = -r; sc.near = 0.1; sc.far = r * 8 + 20;
    sc.updateProjectionMatrix();
    c.lamp.position.set(centre.x, Math.max(size.y, 2.4) - 0.25, centre.z);
    c.lamp.intensity = 2.2 * Math.max(1, (size.x * size.z) / 12);
    c.renderer.shadowMap.needsUpdate = true;
    syncLiveMirrors();

    if (!c.fitted) {
      c.fitted = true;
      const [p, t] = fitView(box);
      c.camera.position.copy(p);
      c.controls.target.copy(t);
      c.controls.update();
    }
    c.render();
  }, [scene, room]);

  // Trackpad-friendly: in "slide" mode a plain one-finger/left drag moves the view sideways.
  useEffect(() => {
    const c = ctx.current;
    if (!c) return;
    c.controls.mouseButtons = {
      LEFT: navMode === "slide" ? THREE.MOUSE.PAN : THREE.MOUSE.ROTATE,
      MIDDLE: THREE.MOUSE.DOLLY,
      RIGHT: navMode === "slide" ? THREE.MOUSE.ROTATE : THREE.MOUSE.PAN,
    };
    c.controls.touches = { ONE: navMode === "slide" ? THREE.TOUCH.PAN : THREE.TOUCH.ROTATE, TWO: THREE.TOUCH.DOLLY_PAN };
  }, [navMode]);

  // Placing a product: show its ghost (it appears under the pointer); R turns it, Esc cancels.
  useEffect(() => {
    const c = ctx.current;
    if (!c) return;
    if (placing) c.showGhost(placing.preview, placing.config, placing.rot, null);
    else c.clearGhost();
  }, [placing?.preview, placing?.config]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    if (!placing) return;
    const gh = ghostRef.current;
    if (gh && !gh.moving) gh.rot = placing.rot;
    const k = (e: KeyboardEvent) => {
      if ((e.target as HTMLElement)?.closest?.("input, textarea, select")) return;
      if (e.key === "Escape") onCancelPlacing();
      if (e.key.toLowerCase() === "r") onTurnPlacing();
    };
    window.addEventListener("keydown", k);
    return () => window.removeEventListener("keydown", k);
  }, [placing, onCancelPlacing, onTurnPlacing]);

  // Mirrors in the live view: at High quality they show real reflections of the room (drawn at a
  // lower resolution than in final renders); at Standard they show a reflection of a soft studio
  // light instead, which costs nothing. Final renders always use full-resolution reflections.
  const liveMirrors = useRef<THREE.Mesh[]>([]);
  const qualityNow = useRef(quality);
  qualityNow.current = quality;
  const syncLiveMirrors = () => {
    const c = ctx.current;
    if (!c) return;
    disposeMirrors(liveMirrors.current);
    liveMirrors.current = [];
    if (qualityNow.current !== "high") return;
    const centre = new THREE.Box3().setFromObject(c.group).getCenter(new THREE.Vector3());
    liveMirrors.current = addMirrors(c.group, centre, 512, true);
  };

  // Graphics quality: High renders through a composer with soft corner shading (GTAO) and sharper shadows.
  useEffect(() => {
    const c = ctx.current;
    if (!c) return;
    const high = quality === "high";
    syncLiveMirrors();
    // Standard: modest resolution, hard-edged shadows, no corner shading. High: full screen
    // resolution, soft shadows, sharper shadow maps, corner shading and finer curves.
    const full = Math.min(window.devicePixelRatio || 1, high ? 2 : 1.25);
    c.res = { full, low: high ? Math.min(1, full) : 0.75 };
    c.renderer.setPixelRatio(full);
    // Frosted and privacy glass blur what's behind them from an extra picture of the room; at
    // Standard that picture is drawn at half size (it's blurred anyway), keeping laptops smooth.
    c.renderer.transmissionResolutionScale = high ? 1 : 0.5;
    c.renderer.shadowMap.type = high ? THREE.PCFSoftShadowMap : THREE.PCFShadowMap;
    c.renderer.shadowMap.needsUpdate = true;
    c.sun.shadow.mapSize.set(high ? 2048 : 1024, high ? 2048 : 1024);
    c.sun.shadow.map?.dispose();
    c.sun.shadow.map = null;
    c.composer?.dispose();
    c.composer = null;
    c.gtao = null;
    const el = host.current;
    const w = el?.clientWidth || 1;
    const h = el?.clientHeight || 1;
    c.renderer.setSize(w, h, false);
    if (high) {
      const composer = new EffectComposer(c.renderer);
      composer.addPass(new RenderPass(c.world, c.camera));
      const gtao = new GTAOPass(c.world, c.camera, w, h);
      gtao.updateGtaoMaterial({ radius: 0.3, distanceExponent: 1.5, thickness: 0.15, scale: 1.1, samples: 12 });
      gtao.updatePdMaterial({ lumaPhi: 10, depthPhi: 6, normalPhi: 6, radius: 4, rings: 2, samples: 16 });
      gtao.blendIntensity = 0.9;
      composer.addPass(gtao);
      composer.addPass(new OutputPass());
      composer.setPixelRatio(c.renderer.getPixelRatio());
      composer.setSize(w, h);
      c.composer = composer;
      c.gtao = gtao;
    }
    c.render();
  }, [quality]);

  // Selection or wall mode changed: just redraw.
  useEffect(() => { ctx.current?.render(); }, [selected, wallMode]);

  useImperativeHandle(ref, () => ({
    top() {
      const c = ctx.current;
      if (!c) return;
      const box = new THREE.Box3().setFromObject(c.group);
      const centre = box.getCenter(new THREE.Vector3());
      const size = box.getSize(new THREE.Vector3());
      const d = Math.max(size.x, size.z) / (2 * Math.tan((c.camera.fov * Math.PI) / 360)) * 1.25 + size.y;
      // A tiny offset keeps the orbit controls' "up" stable.
      c.animate(new THREE.Vector3(centre.x, d, centre.z + 0.001), new THREE.Vector3(centre.x, 0, centre.z));
    },
    fit() {
      const c = ctx.current;
      if (!c) return;
      const [p, t] = fitView(new THREE.Box3().setFromObject(c.group));
      c.animate(p, t);
    },
    turn(dir) {
      const c = ctx.current;
      if (!c) return;
      const t = c.controls.target.clone();
      const off = c.camera.position.clone().sub(t).applyAxisAngle(new THREE.Vector3(0, 1, 0), (dir * Math.PI) / 2);
      c.animate(t.clone().add(off), t);
    },
    async finalRender(W, H, samples, onProgress, cancelled, view = "current") {
      const c = ctx.current;
      if (!c) return null;
      const canvas = document.createElement("canvas");
      const r = new THREE.WebGLRenderer({ canvas, antialias: false, preserveDrawingBuffer: true, powerPreference: "high-performance" });
      // The picture is taken of a copy of the room as it would be finished: no selection glow, and
      // for an eye-level shot every wall standing (the cut-away walls are only a designer's aid).
      const saved = { ...props.current };
      const eyeLevel = view === "eye" || view === "eye2" || view === "eye3" || view === "eye4" || view === "doorway";
      props.current = { ...props.current, selected: null, wallMode: eyeLevel ? "up" : view === "plan" || view === "overview" ? "auto" : props.current.wallMode };
      c.applyWallVisibility();
      // The live view's lower-resolution mirror reflections are left out (the render makes its own).
      for (const m of liveMirrors.current) m.visible = false;
      const scene = c.world.clone(true);
      // Wall materials are shared with the design view, which fades them again below; the copy keeps its own.
      const ownMaterials: THREE.Material[] = [];
      scene.traverse((o) => {
        const m = o as THREE.Mesh;
        if (m.isMesh && m.userData.roomWall) { m.material = (m.material as THREE.Material).clone(); ownMaterials.push(m.material); }
      });
      props.current = { ...props.current, selected: saved.selected, wallMode: saved.wallMode };
      c.applyWallVisibility();
      c.render();
      const added: THREE.Object3D[] = [];
      try {
        r.setPixelRatio(1);
        r.setSize(W, H, false);
        r.toneMapping = c.renderer.toneMapping;
        r.toneMappingExposure = c.renderer.toneMappingExposure * (eyeLevel ? 1.08 : 1);
        r.outputColorSpace = c.renderer.outputColorSpace;
        r.shadowMap.enabled = true;
        r.shadowMap.type = THREE.PCFSoftShadowMap;
        r.localClippingEnabled = true;
        // Lighting reflections are made again on this renderer (GPU textures can't be shared).
        const pm = new THREE.PMREMGenerator(r);
        scene.environment = pm.fromScene(new RoomEnvironment(), 0.04).texture;
        pm.dispose();
        const room = props.current.room;
        const box = new THREE.Box3().setFromObject(c.group);
        const ceiling = (room.ceilingMm || 2400) / 1000;
        // Lights of the copy: sharper sun shadows, and the ceiling light casts soft shadows too, which
        // gives the contact shadows under wall units and round the feet of furniture.
        let sun: THREE.DirectionalLight | null = null;
        let lamp: THREE.PointLight | null = null;
        scene.traverse((o) => {
          const l = o as THREE.DirectionalLight;
          if (l.isDirectionalLight && l.castShadow) {
            sun = l;
            l.shadow.mapSize.set(W > 2000 ? 4096 : 3072, W > 2000 ? 4096 : 3072);
            l.shadow.map = null;
          }
          const p = o as THREE.PointLight;
          if (p.isPointLight) {
            lamp = p;
            p.castShadow = true;
            p.shadow.mapSize.set(1024, 1024);
            p.shadow.bias = -0.002;
            p.shadow.normalBias = 0.03;
            p.shadow.camera.near = 0.05;
            p.shadow.camera.far = 30;
            p.shadow.map = null;
          }
        });
        const sunL = sun as THREE.DirectionalLight | null;
        const lampL = lamp as THREE.PointLight | null;
        const sunHome = sunL ? sunL.position.clone() : new THREE.Vector3();
        const lampHome = lampL ? lampL.position.clone() : new THREE.Vector3();
        const sunSpread = sunL ? sunL.position.distanceTo(box.getCenter(new THREE.Vector3())) * 0.035 : 0;
        // Real reflections in the room's mirrors.
        const mirrors = addMirrors(scene, box.getCenter(new THREE.Vector3()), Math.min(2048, Math.max(1024, W / 2)));
        added.push(...mirrors);
        const realLight = room.ceilingLight && room.ceilingLight.widthMm > 0 ? room.ceilingLight : null;
        if (eyeLevel && realLight) {
          // The real ceiling light chosen, at its own size and finish: a lit diffuser under a body in
          // the product's colour, and light spread down and out into the room from each one.
          const wM = realLight.widthMm / 1000, hM = Math.max(0.02, Math.min(0.3, realLight.heightMm / 1000));
          const c = realLight.colour.toLowerCase();
          const bodyColour = /black/.test(c) ? "#1E1F22" : /brass|gold/.test(c) ? "#B08D57" : /chrome|nickel|silver/.test(c) ? "#C9CCD1" : "#F2F2EF";
          const metal = /chrome|nickel|silver|brass|gold/.test(c) ? 0.85 : 0.05;
          for (const [px0, py0] of realLight.positions) {
            const px = px0 / 1000, py = py0 / 1000;
            const glow = new THREE.PointLight("#FFF1DE", 2.4, 7, 1.6);
            glow.position.set(px, ceiling - hM - 0.05, -py);
            glow.castShadow = false;
            scene.add(glow);
            added.push(glow as unknown as THREE.Mesh);
            const square = realLight.shape === "square";
            const bodyGeo = square ? new THREE.BoxGeometry(wM, hM * 0.55, wM) : new THREE.CylinderGeometry(wM / 2, wM / 2 * 0.96, hM * 0.55, 48);
            const body = new THREE.Mesh(bodyGeo, new THREE.MeshStandardMaterial({ color: bodyColour, roughness: 0.35, metalness: metal }));
            body.position.set(px, ceiling - hM * 0.275, -py);
            const dGeo = square ? new THREE.BoxGeometry(wM * 0.9, hM * 0.45, wM * 0.9) : new THREE.CylinderGeometry(wM / 2 * 0.9, wM / 2 * 0.82, hM * 0.45, 48);
            const diffuser = new THREE.Mesh(dGeo, new THREE.MeshStandardMaterial({ color: "#FFFFFF", emissive: new THREE.Color("#FFF6E8"), emissiveIntensity: 1.4, roughness: 0.6 }));
            diffuser.position.set(px, ceiling - hM * 0.55 - hM * 0.225, -py);
            scene.add(body, diffuser);
            added.push(body, diffuser);
          }
        } else if (eyeLevel) {
          // Recessed downlights in the ceiling: a soft pool of light under each, as in a finished room.
          const xs = room.corners.map((q) => q[0] / 1000), ys = room.corners.map((q) => q[1] / 1000);
          const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
          const nx = Math.max(1, Math.round((x1 - x0) / 1.4)), ny = Math.max(1, Math.round((y1 - y0) / 1.4));
          for (let i = 0; i < nx; i++) for (let j = 0; j < ny; j++) {
            const px = x0 + ((i + 0.5) * (x1 - x0)) / nx, py = y0 + ((j + 0.5) * (y1 - y0)) / ny;
            if (!pointIn([px * 1000, py * 1000], room.corners)) continue;
            const spot = new THREE.SpotLight("#FFF1DE", 2.2, 6, Math.PI / 3.2, 0.8, 1.6);
            spot.position.set(px, ceiling - 0.02, -py);
            spot.target.position.set(px, 0, -py);
            spot.castShadow = false;
            scene.add(spot, spot.target);
            added.push(spot as unknown as THREE.Mesh, spot.target as unknown as THREE.Mesh);
            const disc = new THREE.Mesh(new THREE.CircleGeometry(0.045, 32), new THREE.MeshBasicMaterial({ color: "#FFF8EC" }));
            disc.rotation.x = Math.PI / 2;
            disc.position.set(px, ceiling - 0.003, -py);
            const ring = new THREE.Mesh(new THREE.RingGeometry(0.045, 0.055, 32), new THREE.MeshStandardMaterial({ color: "#F2F2F0", roughness: 0.4, metalness: 0.2, side: THREE.DoubleSide }));
            ring.rotation.x = Math.PI / 2;
            ring.position.set(px, ceiling - 0.004, -py);
            scene.add(disc, ring);
            added.push(disc, ring);
          }
        }
        if (eyeLevel) {
          // A ceiling, so looking across the room shows a room rather than the sky. It doesn't block the
          // daylight (it casts no shadow); it is lit by the ceiling light and the room's bounce light.
          const shape = new THREE.Shape(room.corners.map(([x, y]) => new THREE.Vector2(x / 1000, y / 1000)));
          const geo = new THREE.ShapeGeometry(shape);
          geo.rotateX(-Math.PI / 2);
          // Light bounced up from the floor and walls keeps a real ceiling bright; a little of its own
          // colour stands in for that bounce (the downlights shine down, not up).
          // The ceiling's own finish (smooth or stippled, a colour or a real paint); the light it
          // gets back from the room is stood in for by a little of its own colour.
          const fin = room.ceilingFinish ? finishMaterial(room.ceilingFinish, 8) : null;
          const ceilMat = fin ?? new THREE.MeshStandardMaterial({ color: "#F4F2EE", roughness: 0.95 });
          ceilMat.side = THREE.DoubleSide;
          ceilMat.emissive = ceilMat.color.clone();
          if (fin?.map) ceilMat.emissiveMap = fin.map;
          ceilMat.emissiveIntensity = 0.32;
          const ceil = new THREE.Mesh(geo, ceilMat);
          ceil.position.y = ceiling;
          ceil.receiveShadow = false;
          ceil.castShadow = false;
          scene.add(ceil);
          added.push(ceil);
        }
        const cam = c.camera.clone();
        let shiftY = 0;
        if (view === "plan" || view === "overview") {
          // From above: the plan straight down, or a high three-quarter view of the whole room.
          const size = box.getSize(new THREE.Vector3());
          const mid = box.getCenter(new THREE.Vector3());
          const span = Math.max(size.x, size.z);
          if (view === "plan") {
            cam.fov = 40;
            const h = (span / 2 / Math.tan((cam.fov * Math.PI) / 360)) * Math.max(1, (size.x / size.z) / (W / H)) * 1.15 + 1;
            cam.position.set(mid.x, h, mid.z + 0.001);
            cam.up.set(0, 0, -1);
            cam.lookAt(mid.x, 0, mid.z);
          } else {
            cam.fov = 45;
            cam.position.set(mid.x - span * 0.55, span * 1.05 + 1.2, mid.z + span * 0.75);
            cam.up.set(0, 1, 0);
            cam.lookAt(mid.x, 0.6, mid.z);
          }
          cam.near = 0.05;
          cam.far = 100;
        }
        if (eyeLevel) {
          const shot = eyeShot(room, props.current.placed, W / H, ceiling, view === "eye2" ? 1 : view === "eye3" ? 2 : view === "eye4" ? 3 : view === "doorway" ? "door" : 0);
          cam.fov = shot.fov;
          cam.position.copy(shot.pos);
          cam.up.set(0, 1, 0);
          cam.lookAt(shot.target);
          cam.near = 0.05;
          shiftY = shot.shift * H;
          // Daylight as if from a window over the photographer's left shoulder, about 50° up, so units
          // throw soft shadows sideways onto the wall and worktop instead of straight behind themselves.
          if (sunL) {
            const look = shot.target.clone().sub(shot.pos).setY(0).normalize();
            const left = new THREE.Vector3(look.z, 0, -look.x);
            const d = sunHome.distanceTo(box.getCenter(new THREE.Vector3()));
            const dir = left.multiplyScalar(0.75).add(look.clone().multiplyScalar(0.35)).normalize();
            sunHome.copy(box.getCenter(new THREE.Vector3())).add(dir.multiplyScalar(-d * 0.62)).add(new THREE.Vector3(0, d * 0.78, 0));
            sunL.position.copy(sunHome);
          }
        }
        // Photographic balance: less flat fill light and more of the shaped lights (daylight and the
        // ceiling fitting), so forms read clearly, with the exposure lifted to keep the room bright.
        scene.traverse((o) => {
          const hl = o as THREE.HemisphereLight;
          if (hl.isHemisphereLight) hl.intensity *= 0.6;
          const dl = o as THREE.DirectionalLight;
          if (dl.isDirectionalLight && !dl.castShadow) dl.intensity *= 0.6;
        });
        scene.environmentIntensity = (scene.environmentIntensity ?? 1) * 0.8;
        if (sunL) sunL.intensity *= 1.15;
        if (lampL) lampL.intensity *= 2.6;
        r.toneMappingExposure *= 1.04;
        cam.aspect = W / H;
        cam.updateProjectionMatrix();
        const composer = new EffectComposer(r);
        composer.addPass(new RenderPass(scene, cam));
        const gtao = new GTAOPass(scene, cam, W, H);
        gtao.updateGtaoMaterial({ radius: 0.25, distanceExponent: 1.6, thickness: 0.1, scale: 1.15, samples: 24, screenSpaceRadius: false });
        // Stronger smoothing of the corner shading than the live view: without it thin parts (taps,
        // handles) leave a speckled halo on the wall behind them.
        gtao.updatePdMaterial({ lumaPhi: 10, depthPhi: 6, normalPhi: 6, radius: Math.round(4 * W / 1920), rings: 3, samples: 24 });
        gtao.blendIntensity = 0.95;
        composer.addPass(gtao);
        composer.addPass(new OutputPass());
        composer.setPixelRatio(1);
        composer.setSize(W, H);
        const gl = r.getContext();
        const sum = new Uint16Array(W * H * 4);
        const px = new Uint8Array(W * H * 4);
        // The corner shading samples in a fixed pattern of directions per pixel; turning the pattern a
        // little each pass makes the 16 passes average into smooth shading instead of a speckled halo.
        const noise = (gtao as unknown as { gtaoNoiseTexture?: THREE.DataTexture }).gtaoNoiseTexture;
        const noiseBase = noise ? Uint8Array.from(noise.image.data as Uint8Array) : null;
        const turnNoise = (k: number) => {
          if (!noise || !noiseBase) return;
          const d = noise.image.data as Uint8Array;
          const n = noiseBase.length / 4;
          const turn = (2 * Math.PI * k) / (samples * n);
          for (let i = 0; i < n; i++) {
            const a = Math.atan2(noiseBase[i * 4 + 1] / 127.5 - 1, noiseBase[i * 4] / 127.5 - 1) + turn;
            d[i * 4] = Math.round((Math.cos(a) * 0.5 + 0.5) * 255);
            d[i * 4 + 1] = Math.round((Math.sin(a) * 0.5 + 0.5) * 255);
            d[i * 4 + 3] = Math.round(255 * ((k * 7) % samples) / Math.max(1, samples - 1));
          }
          noise.needsUpdate = true;
        };
        const halton = (i: number, b: number) => { let f = 1, x = 0; while (i > 0) { f /= b; x += f * (i % b); i = Math.floor(i / b); } return x; };
        for (let k = 0; k < samples; k++) {
          if (cancelled()) return null;
          // A sub-pixel shift per pass; the average gives smooth edges.
          cam.setViewOffset(W, H, halton(k + 1, 2) - 0.5, shiftY + halton(k + 1, 3) - 0.5, W, H);
          // Each pass moves the lights a little (over a disc), so the averaged shadows have the soft
          // edges of real daylight and a real ceiling fitting rather than a hard pin-point edge.
          const a = 2 * Math.PI * halton(k + 1, 5), rr = Math.sqrt(halton(k + 1, 7));
          if (sunL) { sunL.position.copy(sunHome).add(new THREE.Vector3(Math.cos(a) * rr * sunSpread, 0, Math.sin(a) * rr * sunSpread)); sunL.shadow.needsUpdate = true; }
          if (lampL) { lampL.position.copy(lampHome).add(new THREE.Vector3(Math.cos(a + 1) * rr * 0.3, 0, Math.sin(a + 1) * rr * 0.3)); lampL.shadow.needsUpdate = true; }
          turnNoise(k);
          composer.render();
          gl.readPixels(0, 0, W, H, gl.RGBA, gl.UNSIGNED_BYTE, px);
          for (let i = 0; i < px.length; i++) sum[i] += px[i];
          onProgress((k + 1) / samples);
          await new Promise((res) => setTimeout(res, 0));
        }
        if (cancelled()) return null;
        // Average, and turn the picture the right way up (the GPU reads from the bottom row).
        const out = document.createElement("canvas");
        out.width = W;
        out.height = H;
        const g = out.getContext("2d");
        if (!g) return null;
        const img = g.createImageData(W, H);
        for (let y = 0; y < H; y++) {
          const src = (H - 1 - y) * W * 4;
          const dst = y * W * 4;
          for (let i = 0; i < W * 4; i++) img.data[dst + i] = Math.round(sum[src + i] / samples);
        }
        g.putImageData(img, 0, 0);
        composer.dispose();
        gtao.dispose();
        scene.environment?.dispose();
        return out.toDataURL("image/png");
      } finally {
        for (const m of ownMaterials) m.dispose();
        for (const o of added) { const m = o as THREE.Mesh; m.geometry?.dispose(); (m.material as THREE.Material | undefined)?.dispose?.(); (m.userData.mirrorTarget as THREE.WebGLRenderTarget | undefined)?.dispose(); }
        for (const m of liveMirrors.current) m.visible = true;
        scene.traverse((o) => { const l = o as THREE.DirectionalLight; if ((l.isDirectionalLight || (o as THREE.PointLight).isPointLight) && l.shadow) l.shadow.map?.dispose(); });
        r.dispose();
        r.forceContextLoss();
      }
    },
  }), []);

  const selOpening = selected?.kind === "opening" ? room.openings.find((o) => o.label === selected.label) : null;
  const isWindow = selOpening && (selOpening.kind === "window" || selOpening.kind === "fixedWindow");
  return (
    <div className="viewport" ref={host}>
      <div className="vp-handles" ref={handles} style={{ display: "none" }}>
        <button className="vp-handle" data-handle="along" title="Drag left or right to move it along the wall">
          <span aria-hidden="true">◀ ▶</span> Move
        </button>
        {isWindow && (
          <button className="vp-handle" data-handle="height" title="Drag up or down to change its height above the floor">
            <span aria-hidden="true">▲ ▼</span> Height
          </button>
        )}
      </div>
      <div className="vp-readout" ref={readout} style={{ display: "none" }} />
      <div className="vp-item-handles" ref={itemHandles} style={{ display: "none" }}>
        <button className="vp-handle" data-item-move="1" title="Drag to move it. It snaps against walls and next to other units.">
          <span aria-hidden="true">✥</span> Move
        </button>
        {selected?.kind === "item" && (
          <>
            <button className="vp-handle round" title="Turn it a quarter to the left" onClick={() => onTurnItem(selected.id, 90)}>↺</button>
            <button className="vp-handle round" title="Turn it a quarter to the right" onClick={() => onTurnItem(selected.id, -90)}>↻</button>
          </>
        )}
      </div>
      {placing && (
        <div className="vp-placing">
          <span>Click in the room to put it down. It snaps against the walls.</span>
          <button className="btn sm" onClick={onTurnPlacing}>↻ Turn (R)</button>
          <button className="btn sm" onClick={onCancelPlacing}>Cancel (Esc)</button>
        </div>
      )}
    </div>
  );
});

const BLACK = new THREE.Color(0, 0, 0);

const SKIRTING_H = 0.12;
const SKIRTING_D = 0.018;
let shadeTexture: THREE.Texture | null = null;
/** A soft dark-to-clear gradient used for the shading where floor meets wall. */
function floorShade(): THREE.Texture {
  if (shadeTexture) return shadeTexture;
  const c = document.createElement("canvas");
  c.width = 4;
  c.height = 64;
  const g = c.getContext("2d") as CanvasRenderingContext2D;
  const grad = g.createLinearGradient(0, 0, 0, 64);
  grad.addColorStop(0, "rgba(0,0,0,0.38)");
  grad.addColorStop(0.35, "rgba(0,0,0,0.14)");
  grad.addColorStop(1, "rgba(0,0,0,0)");
  g.fillStyle = grad;
  g.fillRect(0, 0, 4, 64);
  shadeTexture = new THREE.CanvasTexture(c);
  // Dark edge at v = 0, which ends up against the wall once the strip is laid on the floor.
  shadeTexture.flipY = false;
  return shadeTexture;
}

/**
 * Skirting boards along every wall (broken at doorways) and a soft shadow on the floor where it meets
 * the walls. Both are presentation only: they follow the room and are rebuilt with it.
 */
function buildExtras(extras: THREE.Group, room: RoomView) {
  for (const o of extras.children) {
    const m = o as THREE.Mesh;
    m.geometry?.dispose();
    (m.material as THREE.Material)?.dispose();
  }
  extras.clear();
  const skirtMat = new THREE.MeshStandardMaterial({ color: "#F7F6F2", roughness: 0.45 });
  const shadeMat = new THREE.MeshBasicMaterial({ map: floorShade(), transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 });
  const skirts: THREE.BufferGeometry[] = [];
  const shades: THREE.BufferGeometry[] = [];
  for (const w of room.walls) {
    const len = Math.hypot(w.end[0] - w.start[0], w.end[1] - w.start[1]);
    if (len < 50) continue;
    const u = new THREE.Vector2((w.end[0] - w.start[0]) / len, (w.end[1] - w.start[1]) / len);
    const inward = new THREE.Vector2(-w.outward[0], -w.outward[1]);
    const angle = Math.atan2(u.y, u.x);
    // Doorways (with their architraves) interrupt the skirting.
    const gaps = room.openings
      .filter((o) => o.wall === w.index && o.span && (o.kind === "door" || o.kind === "doubleDoor" || o.kind === "opening"))
      .map((o) => [(o.span as [number, number])[0] - 70, (o.span as [number, number])[1] + 70] as [number, number])
      .sort((a, b) => a[0] - b[0]);
    const pieces: [number, number][] = [];
    let from = 0;
    for (const [a, b] of gaps) { if (a > from) pieces.push([from, a]); from = Math.max(from, b); }
    if (from < len) pieces.push([from, len]);
    for (const [a, b] of pieces) {
      const l = (b - a) / 1000;
      if (l < 0.02) continue;
      const mid = (a + b) / 2;
      const px = (w.start[0] + u.x * mid) / 1000 + (inward.x * SKIRTING_D) / 2;
      const py = (w.start[1] + u.y * mid) / 1000 + (inward.y * SKIRTING_D) / 2;
      const g = new THREE.BoxGeometry(l, SKIRTING_H, SKIRTING_D);
      g.rotateY(angle);
      g.translate(px, SKIRTING_H / 2, -py);
      skirts.push(g);
    }
    // Floor shading: a strip 250 mm wide along the inside face of the wall.
    const sw = 0.25;
    const sg = new THREE.PlaneGeometry(len / 1000, sw);
    sg.rotateX(-Math.PI / 2);
    sg.rotateY(angle);
    const mx = (w.start[0] + u.x * (len / 2)) / 1000 + (inward.x * sw) / 2;
    const my = (w.start[1] + u.y * (len / 2)) / 1000 + (inward.y * sw) / 2;
    sg.translate(mx, 0.002, -my);
    shades.push(sg);
  }
  if (skirts.length) {
    const skirt = new THREE.Mesh(mergeGeometries(skirts), skirtMat);
    skirt.castShadow = false;
    skirt.receiveShadow = true;
    extras.add(skirt);
  }
  if (shades.length) extras.add(new THREE.Mesh(mergeGeometries(shades), shadeMat));
}

/** A three-quarter view from the front-left (the wall A side), high enough to see into the room. */
/**
 * An eye-level shot like an interior photographer's: standing in the corner of the room farthest
 * from the furniture, looking across at it, camera held level so upright edges stay upright, wide
 * enough to take in everything that has been placed, with the frame shifted down (a "shift lens")
 * to show the floor and worktops rather than the ceiling.
 */
/** Where someone stands just inside the room's (first) door, or null when it has none. */
function doorwaySpot(room: RoomView): [number, number] | null {
  const o = room.openings.find((x) => x.span && (x.kind === "door" || x.kind === "doubleDoor" || x.kind === "opening"));
  if (!o?.span) return null;
  const w = room.walls[o.wall];
  const len = w.lengthMm || 1;
  const u = [(w.end[0] - w.start[0]) / len, (w.end[1] - w.start[1]) / len];
  const c = (o.span[0] + o.span[1]) / 2;
  // 450 mm in from the wall's inner face (outward points out of the room).
  return [w.start[0] + u[0] * c - w.outward[0] * 450, w.start[1] + u[1] * c - w.outward[1] * 450];
}

function eyeShot(room: RoomView, items: ItemView[], aspect: number, ceiling: number, rank: number | "door" = 0): { pos: THREE.Vector3; target: THREE.Vector3; fov: number; shift: number } {
  const pts = items.flatMap((it) => it.corners);
  const weight = items.map((it) => it.config.widthMm);
  const total = weight.reduce((a, b) => a + b, 0) || 1;
  const area = room.corners;
  const mid = area.reduce((a, q) => [a[0] + q[0] / area.length, a[1] + q[1] / area.length], [0, 0]);
  const centre: [number, number] = items.length
    ? [items.reduce((a, it, i) => a + it.xMm * weight[i], 0) / total, items.reduce((a, it, i) => a + it.yMm * weight[i], 0) / total]
    : mid;
  // Candidate standing points: each corner, 350 mm in towards the middle of the room, not inside
  // a product. The one farthest from the furniture sees most of it.
  const inside = (p: [number, number]) => items.some((it) => pointIn(p, it.corners));
  const spots = area
    .map((q) => { const dx = mid[0] - q[0], dy = mid[1] - q[1], l = Math.hypot(dx, dy) || 1; return [q[0] + (dx / l) * 420, q[1] + (dy / l) * 420] as [number, number]; })
    .filter((p) => !inside(p));
  // Corners in order of how far they are from the furniture; `rank` 1 is the second-best view.
  const ranked = (spots.length ? spots : [mid]).slice().sort((a, b) => Math.hypot(b[0] - centre[0], b[1] - centre[1]) - Math.hypot(a[0] - centre[0], a[1] - centre[1]));
  const door = rank === "door" ? doorwaySpot(room) : null;
  const from = door && !inside(door) ? door : ranked[Math.min(typeof rank === "number" ? rank : 0, ranked.length - 1)];
  const camH = Math.min(1.4, ceiling - 0.6);
  const pos = toScene(from, camH);
  // Look towards the furniture, turned so the widest spread of it sits in the middle of the frame.
  const look = Math.atan2(centre[1] - from[1], centre[0] - from[0]);
  const angles = pts.map((q) => { let a = Math.atan2(q[1] - from[1], q[0] - from[0]) - look; while (a > Math.PI) a -= 2 * Math.PI; while (a < -Math.PI) a += 2 * Math.PI; return a; });
  const lo = Math.min(-0.5, ...angles), hi = Math.max(0.5, ...angles);
  const yaw = look + (lo + hi) / 2;
  const target = toScene([from[0] + Math.cos(yaw) * 1000, from[1] + Math.sin(yaw) * 1000], camH);
  const hFov = Math.min(84, Math.max(62, ((hi - lo) * 180) / Math.PI * 1.06));
  const fov = (2 * Math.atan(Math.tan((hFov * Math.PI) / 360) / aspect) * 180) / Math.PI;
  // Centre of the frame about 1 m up, at the distance of the furniture.
  const dist = Math.max(1.2, Math.hypot(centre[0] - from[0], centre[1] - from[1]) / 1000);
  const drop = Math.atan((camH - 1.0) / dist);
  const shift = Math.tan(drop) / Math.tan((fov * Math.PI) / 360) / 2;
  return { pos, target, fov, shift: Math.max(0, Math.min(0.22, shift)) };
}

function fitView(box: THREE.Box3): [THREE.Vector3, THREE.Vector3] {
  const centre = box.getCenter(new THREE.Vector3());
  const size = box.getSize(new THREE.Vector3());
  const target = new THREE.Vector3(centre.x, Math.min(size.y * 0.25, 0.6), centre.z);
  const r = Math.max(size.x, size.z, 2.5);
  return [target.clone().add(new THREE.Vector3(-r * 0.5, r * 1.05, r * 1.15)), target];
}
