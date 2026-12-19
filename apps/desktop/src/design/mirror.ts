import * as THREE from "three";

/**
 * Real mirror reflections (final renders, and the live view at High quality at a lower resolution): a flat mirror surface that, each time it is drawn,
 * first draws the room from the mirrored camera (the camera reflected in the mirror's plane, with
 * the near plane cut along the mirror so nothing behind it shows) into a texture, then shows that
 * texture projected onto itself. This is the standard planar-reflection method; the picture in the
 * mirror has the right perspective for wherever the camera stands, and shows the room's lights,
 * shadows and products. Only used for final renders (it draws the scene again per mirror).
 */
export function createMirror(geometry: THREE.BufferGeometry, size: number, tint = new THREE.Color(0.93, 0.95, 0.96)): THREE.Mesh {
  const target = new THREE.WebGLRenderTarget(size, size, { samples: 4, type: THREE.HalfFloatType });
  const textureMatrix = new THREE.Matrix4();
  const material = new THREE.ShaderMaterial({
    uniforms: { color: { value: tint }, tDiffuse: { value: target.texture }, textureMatrix: { value: textureMatrix } },
    vertexShader: /* glsl */ `
      uniform mat4 textureMatrix;
      varying vec4 vUv;
      void main() {
        vUv = textureMatrix * vec4(position, 1.0);
        gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
      }`,
    fragmentShader: /* glsl */ `
      uniform vec3 color;
      uniform sampler2D tDiffuse;
      varying vec4 vUv;
      void main() {
        vec4 base = texture2DProj(tDiffuse, vUv);
        gl_FragColor = vec4(base.rgb * color, 1.0);
        #include <tonemapping_fragment>
        #include <colorspace_fragment>
      }`,
  });
  const mirror = new THREE.Mesh(geometry, material);
  mirror.userData.mirrorTarget = target;
  const plane = new THREE.Plane();
  const normal = new THREE.Vector3();
  const mirrorPos = new THREE.Vector3();
  const camPos = new THREE.Vector3();
  const rotation = new THREE.Matrix4();
  const lookAt = new THREE.Vector3();
  const clip = new THREE.Vector4();
  const view = new THREE.Vector3();
  const aim = new THREE.Vector3();
  const q = new THREE.Vector4();
  const virtual = new THREE.PerspectiveCamera();
  const clipBias = 0.0005;

  mirror.onBeforeRender = (renderer, scene, camera) => {
    mirrorPos.setFromMatrixPosition(mirror.matrixWorld);
    camPos.setFromMatrixPosition(camera.matrixWorld);
    rotation.extractRotation(mirror.matrixWorld);
    normal.set(0, 0, 1).applyMatrix4(rotation);
    view.subVectors(mirrorPos, camPos);
    // Seen from behind: nothing to reflect.
    if (view.dot(normal) > 0) return;
    view.reflect(normal).negate().add(mirrorPos);
    rotation.extractRotation(camera.matrixWorld);
    lookAt.set(0, 0, -1).applyMatrix4(rotation).add(camPos);
    aim.subVectors(mirrorPos, lookAt).reflect(normal).negate().add(mirrorPos);
    virtual.position.copy(view);
    virtual.up.set(0, 1, 0).applyMatrix4(rotation).reflect(normal);
    virtual.lookAt(aim);
    virtual.far = (camera as THREE.PerspectiveCamera).far;
    virtual.updateMatrixWorld();
    virtual.projectionMatrix.copy(camera.projectionMatrix);
    textureMatrix.set(0.5, 0, 0, 0.5, 0, 0.5, 0, 0.5, 0, 0, 0.5, 0.5, 0, 0, 0, 1);
    textureMatrix.multiply(virtual.projectionMatrix).multiply(virtual.matrixWorldInverse).multiply(mirror.matrixWorld);
    // Oblique near plane along the mirror, so only what is in front of it is drawn.
    plane.setFromNormalAndCoplanarPoint(normal, mirrorPos).applyMatrix4(virtual.matrixWorldInverse);
    clip.set(plane.normal.x, plane.normal.y, plane.normal.z, plane.constant);
    const p = virtual.projectionMatrix.elements;
    q.set((Math.sign(clip.x) + p[8]) / p[0], (Math.sign(clip.y) + p[9]) / p[5], -1, (1 + p[10]) / p[14]);
    clip.multiplyScalar(2 / clip.dot(q));
    p[2] = clip.x;
    p[6] = clip.y;
    p[10] = clip.z + 1 - clipBias;
    p[14] = clip.w;
    mirror.visible = false;
    const prevTarget = renderer.getRenderTarget();
    const prevShadow = renderer.shadowMap.autoUpdate;
    renderer.shadowMap.autoUpdate = false;
    renderer.setRenderTarget(target);
    renderer.state.buffers.depth.setMask(true);
    if (renderer.autoClear === false) renderer.clear();
    renderer.render(scene, virtual);
    renderer.shadowMap.autoUpdate = prevShadow;
    renderer.setRenderTarget(prevTarget);
    mirror.visible = true;
  };
  return mirror;
}

/**
 * Turns the room's mirror glass (meshes whose material key is "glass.mirror") into real mirrors:
 * for each, finds its face towards the room, its size and whether it is round, and puts a
 * reflecting surface just in front of it. Returns the objects added (to dispose of afterwards).
 */
export function addMirrors(scene: THREE.Object3D, roomCentre: THREE.Vector3, size: number, attach = false): THREE.Mesh[] {
  const found: THREE.Mesh[] = [];
  scene.traverse((o) => {
    const m = o as THREE.Mesh;
    if (m.isMesh && m.userData.matKey === "glass.mirror") found.push(m);
  });
  const added: THREE.Mesh[] = [];
  for (const m of found) {
    const g = m.geometry;
    const pos = g.getAttribute("position");
    const idx = g.getIndex();
    if (!pos || !idx) continue;
    m.updateMatrixWorld();
    const world = (i: number) => new THREE.Vector3().fromBufferAttribute(pos, i).applyMatrix4(m.matrixWorld);
    // The face with the most area among upright faces is the mirror's front or back.
    const areaByDir = new Map<string, { n: THREE.Vector3; a: number }>();
    for (let t = 0; t < idx.count; t += 3) {
      const a = world(idx.getX(t)), b = world(idx.getX(t + 1)), c = world(idx.getX(t + 2));
      const n = new THREE.Vector3().subVectors(b, a).cross(new THREE.Vector3().subVectors(c, a));
      const area = n.length() / 2;
      if (area < 1e-8) continue;
      n.normalize();
      if (Math.abs(n.y) > 0.3) continue;
      const k = `${n.x.toFixed(2)},${n.z.toFixed(2)}`;
      const e = areaByDir.get(k) ?? { n, a: 0 };
      e.a += area;
      areaByDir.set(k, e);
    }
    const centre = new THREE.Box3().setFromObject(m).getCenter(new THREE.Vector3());
    const towards = roomCentre.clone().sub(centre).setY(0);
    const faces = [...areaByDir.values()].sort((p, q) => q.a - p.a);
    const front = faces.find((f) => f.n.dot(towards) > 0) ?? faces[0];
    if (!front) continue;
    const n = front.n.clone().setY(0).normalize();
    const u = new THREE.Vector3(0, 1, 0).cross(n).normalize();
    // Extent of the mirror in its own plane, and the plane's position (its frontmost point).
    let u0 = Infinity, u1 = -Infinity, v0 = Infinity, v1 = -Infinity, d = -Infinity;
    const pts: [number, number][] = [];
    for (let i = 0; i < pos.count; i++) {
      const p = world(i);
      const pu = p.dot(u), pv = p.y, pd = p.dot(n);
      u0 = Math.min(u0, pu); u1 = Math.max(u1, pu); v0 = Math.min(v0, pv); v1 = Math.max(v1, pv); d = Math.max(d, pd);
      pts.push([pu, pv]);
    }
    const w = u1 - u0, h = v1 - v0;
    if (w < 0.05 || h < 0.05) continue;
    const cu = (u0 + u1) / 2, cv = (v0 + v1) / 2;
    // Round when every outline point lies about the same distance from the middle.
    const r = Math.min(w, h) / 2;
    const round = Math.abs(w - h) / Math.max(w, h) < 0.03 && pts.every(([pu, pv]) => Math.hypot(pu - cu, pv - cv) < r * 1.06);
    const geo = round ? new THREE.CircleGeometry(r * 0.985, 96) : new THREE.PlaneGeometry(w * 0.99, h * 0.99);
    const mirror = createMirror(geo, size);
    // Position: cu along u, cv up, and the glass's front plane along n (plus 1.5 mm in front).
    const at = u.clone().multiplyScalar(cu).add(n.clone().multiplyScalar(d + 0.0015)).setY(cv);
    mirror.position.copy(at);
    mirror.lookAt(at.clone().add(n));
    scene.add(mirror);
    // In the live view the reflecting surface rides on the mirror's glass, so it is hidden or
    // faded with it (e.g. when its wall is cut away).
    if (attach) m.attach(mirror);
    added.push(mirror);
  }
  return added;
}

export function disposeMirrors(list: THREE.Mesh[]) {
  for (const m of list) {
    m.parent?.remove(m);
    m.geometry.dispose();
    (m.material as THREE.Material).dispose();
    (m.userData.mirrorTarget as THREE.WebGLRenderTarget | undefined)?.dispose();
  }
}
