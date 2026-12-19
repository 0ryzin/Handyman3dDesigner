import * as THREE from "three";
import { RoomEnvironment } from "three/addons/environments/RoomEnvironment.js";
import { designApi, ProductConfig } from "../api";
import { disposeGroup, meshesFrom } from "./ProductPreview3D";

/**
 * Small pictures of a product's generated 3D model, for cards when no photo can be had. One shared
 * renderer draws them one at a time; each picture is kept for the session.
 */
const cache = new Map<string, Promise<string>>();
let renderer: THREE.WebGLRenderer | null = null;
let env: THREE.Texture | null = null;
let queue: Promise<unknown> = Promise.resolve();

function setup() {
  if (renderer) return renderer;
  renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true });
  renderer.setSize(320, 240, false);
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  renderer.toneMapping = THREE.NeutralToneMapping;
  renderer.toneMappingExposure = 0.95;
  env = new THREE.PMREMGenerator(renderer).fromScene(new RoomEnvironment(), 0.04).texture;
  return renderer;
}

async function draw(config: ProductConfig): Promise<string> {
  const scene = await designApi.productPreview(config);
  const r = setup();
  const world = new THREE.Scene();
  world.environment = env;
  world.environmentIntensity = 0.75;
  const sun = new THREE.DirectionalLight(0xffffff, 1.4);
  sun.position.set(2, 3, 3);
  world.add(sun, new THREE.HemisphereLight(0xffffff, 0xdfe3e6, 0.5));
  const g = meshesFrom(scene);
  world.add(g);
  const box = new THREE.Box3().setFromObject(g);
  const c = box.getCenter(new THREE.Vector3());
  const size = box.getSize(new THREE.Vector3());
  const span = Math.max(size.x, size.y * 1.1, size.z);
  const cam = new THREE.PerspectiveCamera(30, 320 / 240, 0.01, 100);
  cam.position.set(c.x + span * 1.1, c.y + span * 0.55, c.z + span * 1.9);
  cam.lookAt(c);
  r.setClearColor(0x000000, 0);
  r.render(world, cam);
  const url = r.domElement.toDataURL("image/png");
  disposeGroup(g);
  return url;
}

/** A picture of the product's model (cached). */
export function modelThumb(config: ProductConfig): Promise<string> {
  const key = JSON.stringify({ ...config, source: null });
  let p = cache.get(key);
  if (!p) {
    p = queue.then(() => draw(config)).catch(() => "");
    queue = p;
    cache.set(key, p);
  }
  return p;
}
