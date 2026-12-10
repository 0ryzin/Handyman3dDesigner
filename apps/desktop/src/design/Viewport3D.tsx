import { forwardRef, useEffect, useImperativeHandle, useRef } from "react";
import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { RoomEnvironment } from "three/addons/environments/RoomEnvironment.js";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { RoomView, SceneView } from "../api";

export type WallMode = "auto" | "up" | "see-through";
export type NavMode = "turn" | "slide";
/** A door/window being dragged: along its wall (distance from the right-hand corner) or up/down (windows). */
export type OpeningDrag = { kind: "along"; fromRightMm: number } | { kind: "height"; sillMm: number };
type Look = "full" | "cut" | "ghost";
export type Picked = { kind: "wall"; index: number } | { kind: "opening"; label: string } | null;

export interface ViewportHandle {
  /** Bird's-eye view straight down onto the room. */
  top(): void;
  /** Back to a view of the whole room. */
  fit(): void;
  /** Turn the view a quarter round. */
  turn(dir: 1 | -1): void;
}

const SELECT = new THREE.Color("#568F72");
/** Height (m) a cut-away wall is cut down to, so you can still see where it is. */
const CUT = 0.3;
const CUT_PLANE = new THREE.Plane(new THREE.Vector3(0, -1, 0), CUT);
const SEE_THROUGH = 0.16;

interface Item { mesh: THREE.Mesh; wall: number | null; opening: string | null; part: string; material: THREE.MeshStandardMaterial; glass: boolean; look: Look }

/** Plan millimetres (y up) → scene metres (y up, plan y becomes −z). */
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
  onDragOpening: (label: string, change: OpeningDrag, done: boolean) => void;
}>(function Viewport3D({ scene, room, wallMode, selected, onPick, navMode, onDragOpening }, ref) {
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
    /** Solid tops shown on walls while they are cut down, so no cut edge is ever visible. */
    caps: Map<number, THREE.Mesh>;
    render: () => void;
    animate: (pos: THREE.Vector3, target: THREE.Vector3) => void;
    sun: THREE.DirectionalLight;
    /** False until the camera has been placed for the first room shown in this renderer. */
    fitted: boolean;
    dispose: () => void;
  } | null>(null);
  const props = useRef({ room, wallMode, selected, onPick, onDragOpening });
  props.current = { room, wallMode, selected, onPick, onDragOpening };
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
    renderer.shadowMap.type = THREE.PCFShadowMap;
    el.appendChild(renderer.domElement);
    renderer.domElement.className = "viewport-canvas";

    const world = new THREE.Scene();
    world.background = new THREE.Color("#E9EDF2");
    const pmrem = new THREE.PMREMGenerator(renderer);
    const envTex = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
    world.environment = envTex;
    world.environmentIntensity = 0.55;

    const hemi = new THREE.HemisphereLight("#ffffff", "#d8d0c4", 1.2);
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

    let frame = 0;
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
      renderer.render(world, camera);
      placeHandles();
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
      const openDoors = new Set(r.openings.filter((o) => o.openDegrees > 0).map((o) => o.label));
      for (const it of c.items) {
        // The selected door/window, and the leaf of an open door, stay whole even when their wall is cut down.
        const keep = it.opening != null && ((sel?.kind === "opening" && sel.label === it.opening) || (openDoors.has(it.opening) && it.part.startsWith("leaf")));
        const hidden = it.wall != null && faded.has(it.wall) && !keep;
        const look: Look = !hidden ? "full" : mode === "see-through" ? "ghost" : "cut";
        const m = it.material;
        const isSel = sel != null && ((sel.kind === "wall" && it.wall === sel.index && it.opening == null) || (sel.kind === "opening" && it.opening === sel.label));
        if (look !== it.look) {
          it.look = look;
          const opacity = it.glass ? (look === "full" ? 0.28 : 0.08) : look === "ghost" ? SEE_THROUGH : 1;
          m.opacity = opacity;
          m.transparent = opacity < 1;
          m.depthWrite = opacity >= 1;
          m.clippingPlanes = look === "cut" ? [CUT_PLANE] : null;
          m.needsUpdate = true;
          it.mesh.castShadow = look === "full" && !it.glass;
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
      if (e.button !== 0 || sel?.kind !== "opening" || !c) return;
      if ((e.target as HTMLElement).closest?.("[data-handle]")) return;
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

    // Picking: a click (not a drag) selects the nearest wall, door or window that isn't faded.
    let down: { x: number; y: number } | null = null;
    const onDown = (e: PointerEvent) => { down = { x: e.clientX, y: e.clientY }; };
    const onUp = (e: PointerEvent) => {
      if (!down || dragRef.current || Math.hypot(e.clientX - down.x, e.clientY - down.y) > 5 || e.button !== 0) { down = null; return; }
      down = null;
      const c = ctx.current;
      if (!c) return;
      const rect = renderer.domElement.getBoundingClientRect();
      const ndc = new THREE.Vector2(((e.clientX - rect.left) / rect.width) * 2 - 1, -((e.clientY - rect.top) / rect.height) * 2 + 1);
      ray.setFromCamera(ndc, camera);
      const targets = c.items.filter((i) => i.look !== "ghost" && !(i.glass && i.look !== "full")).map((i) => i.mesh);
      // A cut-down wall can only be clicked on the part that is still drawn.
      const hit = ray.intersectObjects(targets, false).find((h) => {
        const i = c.items.find((x) => x.mesh === h.object);
        return i && (i.look !== "cut" || h.point.y <= CUT + 0.001);
      });
      const it = hit && c.items.find((i) => i.mesh === hit.object);
      if (!it) props.current.onPick(null);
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
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      render();
    };
    const ro = new ResizeObserver(resize);
    ro.observe(el);

    ctx.current = {
      renderer, camera, controls, world, group, items: [], caps: new Map(), render, animate, sun, fitted: false,
      dispose: () => {
        cancelAnimationFrame(frame);
        ro.disconnect();
        controls.dispose();
        renderer.domElement.removeEventListener("pointerdown", onDown);
        renderer.domElement.removeEventListener("pointerup", onUp);
        el.removeEventListener("pointerdown", onCaptureDown, { capture: true });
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
    for (const it of c.items) { it.mesh.geometry.dispose(); it.material.dispose(); }
    c.group.clear();
    const wallIndexById = new Map(room.walls.map((w) => [w.id, w.index]));
    const openingById = new Map(room.openings.filter((o) => o.id != null).map((o) => [o.id as number, o]));
    const items: Item[] = [];
    for (const m of scene.meshes) {
      // The ceiling is left off so the room can be seen from above (it would hide everything).
      if (m.id.endsWith(":ceiling")) continue;
      const parts = m.id.split(":");
      let wall: number | null = null;
      let opening: string | null = null;
      const part = parts[2] === "part" ? parts.slice(3).join(":") : parts[2] ?? "";
      if (parts[0] === "wall") wall = wallIndexById.get(Number(parts[1])) ?? null;
      if (parts[0] === "opening") {
        const o = openingById.get(Number(parts[1]));
        if (o) { opening = o.label; wall = o.wall; }
      }
      const def = scene.materials[m.material];
      const glass = !!def && (def.transmission > 0.5 || def.key.startsWith("glass"));
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.Float32BufferAttribute(m.positions, 3));
      g.setAttribute("normal", new THREE.Float32BufferAttribute(m.normals, 3));
      g.setIndex(m.indices);
      g.computeBoundingSphere();
      const mat = new THREE.MeshStandardMaterial({
        color: def ? new THREE.Color().setRGB(def.color[0], def.color[1], def.color[2], THREE.LinearSRGBColorSpace) : new THREE.Color("#cccccc"),
        roughness: def?.roughness ?? 0.8,
        metalness: def?.metalness ?? 0,
        transparent: glass,
        opacity: glass ? 0.28 : 1,
        depthWrite: !glass,
        side: THREE.FrontSide,
      });
      const mesh = new THREE.Mesh(g, mat);
      mesh.castShadow = !glass;
      mesh.receiveShadow = true;
      c.group.add(mesh);
      items.push({ mesh, wall, opening, part, material: mat, glass, look: "full" });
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
        const g = new THREE.ShapeGeometry(new THREE.Shape(pts.map((p) => new THREE.Vector2(p[0] / 1000, p[1] / 1000))));
        // Shape is drawn in plan (x, y); lay it flat: plan y → scene −z, at the cut height.
        g.rotateX(-Math.PI / 2);
        g.translate(0, CUT, 0);
        geoms.push(g);
      }
      if (geoms.length === 0) continue;
      const g = geoms.length === 1 ? geoms[0] : mergeGeometries(geoms);
      const capMesh = new THREE.Mesh(g, new THREE.MeshStandardMaterial({ color: "#E8E0D4", roughness: 0.9, side: THREE.DoubleSide }));
      capMesh.visible = false;
      capMesh.receiveShadow = true;
      c.group.add(capMesh);
      c.caps.set(w.index, capMesh);
    }

    // Light and shadow sized to the room.
    const box = new THREE.Box3().setFromObject(c.group);
    const size = box.getSize(new THREE.Vector3());
    const centre = box.getCenter(new THREE.Vector3());
    const r = Math.max(size.x, size.z, 2);
    c.sun.position.set(centre.x - r * 0.5, Math.max(size.y, 2.4) * 4 + r, centre.z + r * 0.7);
    c.sun.target.position.copy(centre);
    const sc = c.sun.shadow.camera;
    sc.left = -r; sc.right = r; sc.top = r; sc.bottom = -r; sc.near = 0.1; sc.far = r * 8 + 20;
    sc.updateProjectionMatrix();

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
    </div>
  );
});

const BLACK = new THREE.Color(0, 0, 0);

/** A three-quarter view from the front-left (the wall A side), high enough to see into the room. */
function fitView(box: THREE.Box3): [THREE.Vector3, THREE.Vector3] {
  const centre = box.getCenter(new THREE.Vector3());
  const size = box.getSize(new THREE.Vector3());
  const target = new THREE.Vector3(centre.x, Math.min(size.y * 0.25, 0.6), centre.z);
  const r = Math.max(size.x, size.z, 2.5);
  return [target.clone().add(new THREE.Vector3(-r * 0.5, r * 1.05, r * 1.15)), target];
}
