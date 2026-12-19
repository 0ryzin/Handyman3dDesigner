import { useEffect, useRef } from "react";
import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { RoomEnvironment } from "three/addons/environments/RoomEnvironment.js";
import { SceneView } from "../api";
import { finishMaterial } from "./finishes";

/**
 * Real-world materials by kind: glazed ceramic with a clear-coat sheen, polished chrome, brushed
 * steel, gloss lacquer, glass that you can see through, and matt surfaces for the rest.
 */
export function productMaterial(def: SceneView["materials"][number] | undefined): THREE.MeshStandardMaterial {
  // Faint walls behind a product in the configurator (not part of the product).
  if (def?.key === "glass.mirror") {
    return new THREE.MeshPhysicalMaterial({ color: new THREE.Color("#E9EEF0"), roughness: 0.02, metalness: 1, envMapIntensity: 1.6 });
  }
  if (def?.key.startsWith("light.")) return new THREE.MeshStandardMaterial({ color: "#FFF8EA", emissive: new THREE.Color("#FFF1D6"), emissiveIntensity: 1.4 });
  if (def?.key === "context.wall") return new THREE.MeshStandardMaterial({ color: "#ECEAE5", roughness: 0.95, transparent: true, opacity: 0.55, depthWrite: false });
  const color = def ? new THREE.Color().setRGB(def.color[0], def.color[1], def.color[2], THREE.LinearSRGBColorSpace) : new THREE.Color("#ccc");
  const key = def?.key ?? "";
  const physical = (p: THREE.MeshPhysicalMaterialParameters) => new THREE.MeshPhysicalMaterial({ color, ...p });
  if (key.startsWith("sanitary.") && key !== "sanitary.seat") {
    const matt = key.includes("matt");
    return physical({ roughness: matt ? 0.45 : 0.12, metalness: 0, clearcoat: matt ? 0.1 : 1, clearcoatRoughness: 0.06, envMapIntensity: 1.1 });
  }
  if (key === "sanitary.seat") return physical({ roughness: 0.28, clearcoat: 0.5, clearcoatRoughness: 0.2 });
  // Metals behave like the real finishes: polished chrome mirrors the room, brushed steel and
  // brushed brass blur it along the brushing, black fittings are powder-coated (not mirror-like).
  if (key === "metal.chrome") return physical({ roughness: 0.04, metalness: 1, envMapIntensity: 1.5 });
  // Satin stainless: kept part-metallic and fairly rough so the bowl reads as grey steel rather than
  // mirroring the bright ceiling (all white from above) or the dark cabinet (black walls).
  if (key === "sink.bowl") return physical({ color: new THREE.Color("#B4BABF").convertSRGBToLinear(), roughness: 0.45, metalness: 0.5, envMapIntensity: 1.2 });
  if (key === "metal.brushed-steel" || key === "appliance.steel") return physical({ roughness: 0.3, metalness: 1, anisotropy: 0.6, envMapIntensity: 1.1 });
  // Composite (granite or quartz) sinks: a matt stone surface with the fine light and dark flecks
  // of the real material, at their real size (UVs are in metres).
  if (key.startsWith("sink.composite")) return physical({ color: new THREE.Color(1, 1, 1), map: speckle(key, color), roughness: 0.62, clearcoat: 0.15, clearcoatRoughness: 0.5 });
  if (key.startsWith("sink.ceramic")) return physical({ roughness: 0.14, clearcoat: 1, clearcoatRoughness: 0.06, envMapIntensity: 1.1 });
  // Coloured stainless (PVD) and other brushed metals: brushed like steel, in their own colour.
  if (["metal.gold-steel", "metal.copper-steel", "metal.graphite-steel", "metal.nickel"].includes(key)) return physical({ roughness: 0.32, metalness: 1, anisotropy: 0.5, envMapIntensity: 1.1 });
  if (key === "metal.bronze") return physical({ roughness: 0.45, metalness: 0.85, clearcoat: 0.2, clearcoatRoughness: 0.4 });
  if (key === "metal.brass") return physical({ color: new THREE.Color("#B8925A").convertSRGBToLinear(), roughness: 0.3, metalness: 1, anisotropy: 0.4, envMapIntensity: 1.1 });
  if (key === "metal.black" || key === "metal.anthracite") return physical({ roughness: 0.48, metalness: 0.25, clearcoat: 0.15, clearcoatRoughness: 0.5 });
  if (key.startsWith("metal.")) return physical({ roughness: def?.roughness ?? 0.4, metalness: def?.metalness ?? 0.8 });
  if (key.startsWith("glass.")) {
    // Clear glass you can see through, with the faint green of real glass and strong reflections
    // at grazing angles so panels and their edges read as glass. Plain transparency (not
    // transmission) so it stays quick on laptop graphics. Frosted, obscure and privacy glass are
    // drawn below with blurred transmission and their surface pattern.
    const frosted = key.includes("frosted");
    const obscure = key.includes("obscure");
    const privacy = key.includes("privacy");
    const milky = frosted || obscure || privacy;
    const tinted = key.includes("tinted");
    // The glass's surface pattern (a bump map, so it catches the light like the real thing):
    // frosted is a fine even satin, obscure has scattered round dimples, privacy is a dense
    // crinkled pattern. Light still comes through; what's behind is broken up rather than hidden
    // by a flat white sheet.
    const normalMap = milky ? glassPattern(privacy ? "privacy" : obscure ? "obscure" : "frosted") : null;
    if (milky) {
      // Patterned glass lets light through but blurs and breaks up what's behind it: drawn with
      // transmission (three.js renders what's behind and blurs it by the roughness), so a garden
      // through a privacy window shows as soft greens and light, not as a white sheet.
      const n = privacy ? 1.0 : obscure ? 0.8 : 0.2;
      return physical({
        color: new THREE.Color(privacy ? "#F1F5F3" : "#F4F7F6"),
        normalMap, normalScale: new THREE.Vector2(n, n),
        roughness: privacy ? 0.55 : obscure ? 0.42 : 0.6, metalness: 0,
        transmission: 1, thickness: privacy ? 4 : 3, ior: 1.5, specularIntensity: 1,
        envMapIntensity: 0.9, side: THREE.DoubleSide,
      });
    }
    return physical({
      color: tinted ? color : new THREE.Color("#DCEBE6"),
      roughness: 0.02, metalness: 0, transparent: true,
      opacity: tinted ? 0.5 : 0.16, depthWrite: false, envMapIntensity: 2.2,
      specularIntensity: 1, ior: 1.5, side: THREE.DoubleSide,
    });
  }
  if (key === "appliance.black-glass" || key === "appliance.oven-glass") return physical({ roughness: 0.1, clearcoat: 0.8, clearcoatRoughness: 0.08 });
  // Gloss doors and panels: a clear lacquer over the colour. Reflections are kept soft and below
  // mirror strength so a pale gloss door reads as its colour, not as a white sheet of light.
  if (key.includes("gloss")) return physical({ roughness: 0.24, clearcoat: 0.5, clearcoatRoughness: 0.14, envMapIntensity: 0.65 });
  return new THREE.MeshStandardMaterial({ color, roughness: def?.roughness ?? 0.6, metalness: def?.metalness ?? 0 });
}

const GLASS_PATTERNS = new Map<string, THREE.Texture>();
const SPECKLES = new Map<string, THREE.Texture>();

/** Fine flecks of a composite sink, over its base colour: one 100 mm tile, repeated. */
function speckle(key: string, base: THREE.Color): THREE.Texture {
  const hit = SPECKLES.get(key);
  if (hit) return hit;
  const size = 256;
  const cv = document.createElement("canvas");
  cv.width = cv.height = size;
  const g = cv.getContext("2d")!;
  const srgb = base.clone().convertLinearToSRGB();
  g.fillStyle = `#${srgb.getHexString()}`;
  g.fillRect(0, 0, size, size);
  let seed = 7;
  const rnd = () => { seed = (seed * 16807) % 2147483647; return seed / 2147483647; };
  const dark = srgb.r + srgb.g + srgb.b < 1.2;
  for (let i = 0; i < 2600; i++) {
    const light = rnd() < (dark ? 0.6 : 0.35);
    const a = 0.25 + rnd() * 0.45;
    g.fillStyle = light ? `rgba(255,255,255,${a * (dark ? 0.45 : 0.9)})` : `rgba(0,0,0,${a * (dark ? 0.6 : 0.25)})`;
    const r = 0.4 + rnd() * 1.1;
    g.beginPath(); g.arc(rnd() * size, rnd() * size, r, 0, Math.PI * 2); g.fill();
  }
  const t = new THREE.CanvasTexture(cv);
  t.colorSpace = THREE.SRGBColorSpace;
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.repeat.set(10, 10);
  t.anisotropy = 4;
  SPECKLES.set(key, t);
  return t;
}

/** A tiling normal map for patterned glass, 100 mm square (product and room UVs are in metres). */
export function glassPattern(kind: "frosted" | "obscure" | "privacy"): THREE.Texture | null {
  const hit = GLASS_PATTERNS.get(kind);
  if (hit) return hit;
  if (typeof document === "undefined") return null;
  const N = 256;
  const h = new Float32Array(N * N);
  // Seeded random numbers, so the pattern is the same every time.
  let seed = kind === "privacy" ? 7 : kind === "obscure" ? 3 : 11;
  const rnd = () => { seed = (seed * 16807) % 2147483647; return seed / 2147483647; };
  const at = (x: number, y: number) => ((y + N) % N) * N + ((x + N) % N);
  if (kind === "frosted") {
    for (let i = 0; i < h.length; i++) h[i] = rnd();
  } else {
    // Round dimples (obscure) or many small overlapping ones (privacy), wrapped at the edges.
    const count = kind === "obscure" ? 70 : 420;
    const [r0, r1] = kind === "obscure" ? [9, 16] : [4, 9];
    for (let k = 0; k < count; k++) {
      const cx = rnd() * N, cy = rnd() * N, r = r0 + rnd() * (r1 - r0);
      for (let y = Math.floor(cy - r); y <= cy + r; y++) for (let x = Math.floor(cx - r); x <= cx + r; x++) {
        const d = Math.hypot(x - cx, y - cy) / r;
        if (d < 1) { const i = at(x, y); h[i] = Math.max(h[i], Math.cos(d * Math.PI / 2)); }
      }
    }
  }
  const c = document.createElement("canvas");
  c.width = c.height = N;
  const ctx = c.getContext("2d");
  if (!ctx) return null;
  const img = ctx.createImageData(N, N);
  const k = kind === "frosted" ? 1.5 : 3;
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
    const dx = (h[at(x + 1, y)] - h[at(x - 1, y)]) * k, dy = (h[at(x, y + 1)] - h[at(x, y - 1)]) * k;
    const len = Math.hypot(dx, dy, 1);
    const o = (y * N + x) * 4;
    img.data[o] = (-dx / len * 0.5 + 0.5) * 255;
    img.data[o + 1] = (dy / len * 0.5 + 0.5) * 255;
    img.data[o + 2] = (1 / len * 0.5 + 0.5) * 255;
    img.data[o + 3] = 255;
  }
  ctx.putImageData(img, 0, 0);
  const t = new THREE.CanvasTexture(c);
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.repeat.set(10, 10);
  t.colorSpace = THREE.NoColorSpace;
  GLASS_PATTERNS.set(kind, t);
  return t;
}

/** Builds three.js meshes for a scene the engine sent (used for previews and the placement ghost). */
export function meshesFrom(scene: SceneView, anisotropy = 4, opacity = 1): THREE.Group {
  const g = new THREE.Group();
  for (const m of scene.meshes) {
    const def = scene.materials[m.material];
    const geo = new THREE.BufferGeometry();
    geo.setAttribute("position", new THREE.Float32BufferAttribute(m.positions, 3));
    geo.setAttribute("normal", new THREE.Float32BufferAttribute(m.normals, 3));
    if (m.uvs?.length) geo.setAttribute("uv", new THREE.Float32BufferAttribute(m.uvs, 2));
    geo.setIndex(m.indices);
    geo.computeBoundingSphere();
    const lib = def && m.uvs?.length ? finishMaterial(def.key, anisotropy) : null;
    const mat = lib ?? productMaterial(def);
    if (opacity < 1) { mat.transparent = true; mat.opacity = opacity; mat.depthWrite = false; }
    const mesh = new THREE.Mesh(geo, mat);
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    mesh.userData.id = m.id;
    g.add(mesh);
  }
  return g;
}

export function disposeGroup(g: THREE.Object3D) {
  g.traverse((o) => {
    const m = o as THREE.Mesh;
    if (m.isMesh || (o as THREE.LineSegments).isLineSegments) { m.geometry.dispose(); (m.material as THREE.Material).dispose(); }
  });
}

/** A small turntable view of one product, updated as its options change. */
export function ProductPreview3D({ scene, height = 300 }: { scene: SceneView | null; height?: number }) {
  const host = useRef<HTMLDivElement>(null);
  const ctx = useRef<{ renderer: THREE.WebGLRenderer; world: THREE.Scene; camera: THREE.PerspectiveCamera; controls: OrbitControls; group: THREE.Group | null; frame: number } | null>(null);

  useEffect(() => {
    const el = host.current;
    if (!el) return;
    const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.5));
    renderer.outputColorSpace = THREE.SRGBColorSpace;
    renderer.toneMapping = THREE.NeutralToneMapping;
    renderer.toneMappingExposure = 0.95;
    renderer.shadowMap.enabled = true;
    el.appendChild(renderer.domElement);
    const world = new THREE.Scene();
    const pmrem = new THREE.PMREMGenerator(renderer);
    world.environment = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
    world.environmentIntensity = 0.7;
    world.add(new THREE.HemisphereLight("#fff", "#d8d0c4", 1.1));
    const sun = new THREE.DirectionalLight("#fff6e8", 1.5);
    sun.position.set(-2, 4, 3);
    sun.castShadow = true;
    sun.shadow.mapSize.set(1024, 1024);
    world.add(sun);
    const floor = new THREE.Mesh(new THREE.CircleGeometry(3, 48), new THREE.ShadowMaterial({ opacity: 0.18 }));
    floor.rotation.x = -Math.PI / 2;
    floor.receiveShadow = true;
    world.add(floor);
    const camera = new THREE.PerspectiveCamera(35, 1, 0.05, 50);
    const controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.autoRotate = true;
    controls.autoRotateSpeed = 0.8;
    controls.enablePan = false;
    controls.maxPolarAngle = Math.PI * 0.49;
    controls.addEventListener("start", () => { controls.autoRotate = false; });
    const c = { renderer, world, camera, controls, group: null as THREE.Group | null, frame: 0 };
    ctx.current = c;
    const loop = () => {
      controls.update();
      renderer.render(world, camera);
      c.frame = requestAnimationFrame(loop);
    };
    const resize = () => {
      const w = el.clientWidth || 1;
      const h = el.clientHeight || 1;
      renderer.setSize(w, h, false);
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
    };
    const ro = new ResizeObserver(resize);
    ro.observe(el);
    resize();
    loop();
    return () => {
      cancelAnimationFrame(c.frame);
      ro.disconnect();
      controls.dispose();
      if (c.group) disposeGroup(c.group);
      pmrem.dispose();
      renderer.dispose();
      el.removeChild(renderer.domElement);
      ctx.current = null;
    };
  }, []);

  useEffect(() => {
    const c = ctx.current;
    if (!c || !scene) return;
    const first = !c.group;
    if (c.group) { c.world.remove(c.group); disposeGroup(c.group); }
    c.group = meshesFrom(scene, 8);
    c.world.add(c.group);
    const box = new THREE.Box3().setFromObject(c.group);
    const size = box.getSize(new THREE.Vector3());
    const centre = box.getCenter(new THREE.Vector3());
    c.controls.target.copy(centre);
    if (first) {
      const r = Math.max(size.x, size.y, size.z) * 1.6 + 0.4;
      c.camera.position.set(centre.x + r * 0.55, centre.y + r * 0.35, centre.z + r);
    }
  }, [scene]);

  return <div className="product-preview" ref={host} style={{ height }} />;
}
