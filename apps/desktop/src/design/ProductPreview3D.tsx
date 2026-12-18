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
  if (key === "metal.brass") return physical({ color: new THREE.Color("#B8925A").convertSRGBToLinear(), roughness: 0.3, metalness: 1, anisotropy: 0.4, envMapIntensity: 1.1 });
  if (key === "metal.black" || key === "metal.anthracite") return physical({ roughness: 0.48, metalness: 0.25, clearcoat: 0.15, clearcoatRoughness: 0.5 });
  if (key.startsWith("metal.")) return physical({ roughness: def?.roughness ?? 0.4, metalness: def?.metalness ?? 0.8 });
  if (key.startsWith("glass.")) {
    // Glass you can see through, with the faint green of real glass and strong reflections at
    // grazing angles so panels and their edges read as glass. Plain transparency (not
    // transmission) so it stays quick on laptop graphics. Frosted glass is milky and diffuse.
    // Obscure (patterned) and privacy glass let light through but hide what is behind: drawn as
    // rougher and less see-through than frosted (an approximation of the look, not a pattern).
    const frosted = key.includes("frosted");
    const obscure = key.includes("obscure");
    const privacy = key.includes("privacy");
    const milky = frosted || obscure || privacy;
    const tinted = key.includes("tinted");
    return physical({
      color: milky ? new THREE.Color(privacy ? "#F4F7F6" : "#F3F6F5") : tinted ? color : new THREE.Color("#DCEBE6"),
      roughness: privacy ? 0.75 : obscure ? 0.42 : frosted ? 0.55 : 0.02, metalness: 0, transparent: true,
      opacity: privacy ? 0.88 : obscure ? 0.78 : frosted ? 0.7 : tinted ? 0.5 : 0.16, depthWrite: false, envMapIntensity: milky ? 0.6 : 2.2,
      specularIntensity: 1, ior: 1.5, side: THREE.DoubleSide,
    });
  }
  if (key === "appliance.black-glass" || key === "appliance.oven-glass") return physical({ roughness: 0.1, clearcoat: 0.8, clearcoatRoughness: 0.08 });
  // Gloss doors and panels: a clear lacquer over the colour. Reflections are kept soft and below
  // mirror strength so a pale gloss door reads as its colour, not as a white sheet of light.
  if (key.includes("gloss")) return physical({ roughness: 0.24, clearcoat: 0.5, clearcoatRoughness: 0.14, envMapIntensity: 0.65 });
  return new THREE.MeshStandardMaterial({ color, roughness: def?.roughness ?? 0.6, metalness: def?.metalness ?? 0 });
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
