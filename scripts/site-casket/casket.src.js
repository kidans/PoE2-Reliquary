// The Reliquary casket: modelled in Blender, lit live, opened by scroll. One pose per page section.
import { ACESFilmicToneMapping, AdditiveBlending, BoxGeometry, BufferAttribute, BufferGeometry, CanvasTexture, Color, DirectionalLight, DoubleSide, Group, MathUtils, Mesh, MeshBasicMaterial, MeshPhysicalMaterial, MeshStandardMaterial, PCFShadowMap, PerspectiveCamera, PlaneGeometry, PMREMGenerator, PointLight, Points, PointsMaterial, Scene, Sprite, SpriteMaterial, SRGBColorSpace, TextureLoader, Vector3, WebGLRenderer } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { MeshoptDecoder } from "three/examples/jsm/libs/meshopt_decoder.module.js";

const hero = document.querySelector(".story");
const canvas = hero?.querySelector("canvas");
const still = matchMedia("(prefers-reduced-motion: reduce)");
const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const span = (p, a, b) => clamp((p - a) / (b - a));
const ease = (x) => x * x * x * (x * (x * 6 - 15) + 10);
const mix = MathUtils.lerp;

function glow(stops) {
  const c = document.createElement("canvas"); c.width = c.height = 256;
  const x = c.getContext("2d"), g = x.createRadialGradient(128, 128, 0, 128, 128, 128);
  stops.forEach(([o, col]) => g.addColorStop(o, col));
  x.fillStyle = g; x.fillRect(0, 0, 256, 256);
  const t = new CanvasTexture(c); t.colorSpace = SRGBColorSpace; return t;
}

function studio(renderer) {
  // Soft candle-lit boxes for the gold to reflect; no HDR download needed.
  const s = new Scene(), pm = new PMREMGenerator(renderer);
  s.background = new Color(0.012, 0.009, 0.007);
  const box = (x, y, z, w, h, c, k) => { const m = new Mesh(new PlaneGeometry(w, h), new MeshBasicMaterial({ color: new Color(...c).multiplyScalar(k), side: DoubleSide })); m.position.set(x, y, z); m.lookAt(0, 0, 0); s.add(m); };
  box(-6, 5, 5, 4, 5, [1, 0.8, 0.56], 9);
  box(7, 2.5, 4, 1.6, 6, [1, 0.6, 0.3], 9);
  box(-8, 1, -1, 1.2, 7, [0.6, 0.72, 1], 5);
  box(2, 8, -4, 8, 2.4, [0.66, 0.78, 1], 5);
  box(0, 1.6, 9, 7, 0.8, [1, 0.86, 0.7], 2.2);
  box(0, -6, 0, 14, 14, [0.16, 0.09, 0.045], 1);
  const t = pm.fromScene(s, 0.035).texture; pm.dispose(); return t;
}

async function start() {
  const small = matchMedia("(max-width: 760px)").matches;
  const renderer = new WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
  renderer.setPixelRatio(Math.min(devicePixelRatio, small ? 1.6 : 1.75));
  renderer.toneMapping = ACESFilmicToneMapping; renderer.toneMappingExposure = 1.02;
  renderer.shadowMap.enabled = true; renderer.shadowMap.type = PCFShadowMap; renderer.shadowMap.autoUpdate = false;

  const scene = new Scene();
  const sky = document.createElement("canvas"); sky.width = 64; sky.height = 512;
  { const x = sky.getContext("2d"), g = x.createLinearGradient(0, 0, 0, 512); g.addColorStop(0, "#0e2060"); g.addColorStop(0.5, "#1b3a94"); g.addColorStop(0.74, "#142c74"); g.addColorStop(1, "#0b1a4b"); x.fillStyle = g; x.fillRect(0, 0, 64, 512); }
  const skyTex = new CanvasTexture(sky); skyTex.colorSpace = SRGBColorSpace; scene.background = skyTex;
  scene.environment = studio(renderer);
  const camera = new PerspectiveCamera(28, 1, 0.1, 60);

  const loader = new GLTFLoader().setMeshoptDecoder(MeshoptDecoder), tex = new TextureLoader();
  const base = new URL("./casket/", document.baseURI);
  const [gltf, ...shots] = await Promise.all([
    loader.loadAsync(new URL("reliquary.glb", base).href),
    ...[...hero.querySelectorAll("[data-relic]")].map((el) => tex.loadAsync(el.src)),
  ]);

  const hammer = (m, amp) => {
    m.onBeforeCompile = (s) => {
      s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nvarying vec3 vOP;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvOP=transformed*length(modelMatrix[0].xyz);");
      s.fragmentShader = s.fragmentShader.replace("#include <common>", `#include <common>
varying vec3 vOP;
float hh(vec3 p){p=fract(p*.3183+.1);p*=17.;return fract(p.x*p.y*p.z*(p.x+p.y+p.z));}
float nn(vec3 x){vec3 i=floor(x),f=fract(x);f=f*f*(3.-2.*f);return mix(mix(mix(hh(i),hh(i+vec3(1,0,0)),f.x),mix(hh(i+vec3(0,1,0)),hh(i+vec3(1,1,0)),f.x),f.y),mix(mix(hh(i+vec3(0,0,1)),hh(i+vec3(1,0,1)),f.x),mix(hh(i+vec3(0,1,1)),hh(i+vec3(1,1,1)),f.x),f.y),f.z);}`)
        .replace("#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\nroughnessFactor*=.78+.5*nn(vOP*7.);")
        .replace("#include <normal_fragment_maps>", `#include <normal_fragment_maps>
{vec3 q=vOP*34.;float e=.35,n0=nn(q);vec3 g=vec3(nn(q+vec3(e,0,0))-n0,nn(q+vec3(0,e,0))-n0,nn(q+vec3(0,0,e))-n0);normal=normalize(normal-${amp.toFixed(3)}*(viewMatrix*vec4(g,0.)).xyz);}`);
    };
    return m;
  };
  const mats = {
    gold: hammer(new MeshStandardMaterial({ color: "#f0c068", metalness: 1, roughness: 0.25, vertexColors: true }), 0.1),
    gold2: hammer(new MeshStandardMaterial({ color: "#c99548", metalness: 1, roughness: 0.4, vertexColors: true }), 0.42),
    ivory: new MeshStandardMaterial({ color: "#fffaf0", roughness: 0.6, emissive: "#8f8a7c", emissiveIntensity: 0.55 }),
    enamel: new MeshPhysicalMaterial({ color: "#1a3fae", roughness: 0.32, clearcoat: 1, clearcoatRoughness: 0.08, vertexColors: true }),
    garnet: new MeshPhysicalMaterial({ color: "#7c0410", roughness: 0.12, clearcoat: 1, clearcoatRoughness: 0.03, emissive: "#5a0008", emissiveIntensity: 0.5, envMapIntensity: 1.3 }),
    velvet: new MeshStandardMaterial({ color: "#5d0f10", roughness: 0.95, vertexColors: true, side: DoubleSide }),
  };
  const casket = gltf.scene;
  casket.traverse((o) => { if (o.isMesh) { o.material = mats[o.material.name] || mats.gold; o.castShadow = o.receiveShadow = true; o.frustumCulled = false; } });
  const word = casket.getObjectByName("word"); word.removeFromParent(); word.traverse((o) => { o.castShadow = o.receiveShadow = false; }); scene.add(word);
  const wordScale = word.scale.clone();
  scene.add(casket);

  // The desk: a dark plane over a mirrored casket, so the gold sits in its own reflection.
  let twin = null;
  if (!small) { twin = casket.clone(true); twin.scale.y = -1; twin.traverse((o) => { o.castShadow = o.receiveShadow = false; }); scene.add(twin); }
  const fade = document.createElement("canvas"); fade.width = fade.height = 512;
  { const x = fade.getContext("2d"), g = x.createRadialGradient(256, 256, 20, 256, 256, 256); g.addColorStop(0, small ? "#fff" : "#d6d6d6"); g.addColorStop(0.35, small ? "#eee" : "#d0d0d0"); g.addColorStop(1, "#000"); x.fillStyle = "#000"; x.fillRect(0, 0, 512, 512); x.fillStyle = g; x.fillRect(0, 0, 512, 512); }
  const desk = new Mesh(new PlaneGeometry(26, 26), new MeshStandardMaterial({ color: "#0a2272", roughness: 1, metalness: 0, transparent: true, alphaMap: new CanvasTexture(fade), envMapIntensity: 0.25 }));
  desk.rotation.x = -Math.PI / 2; desk.receiveShadow = true; scene.add(desk);
  const pool = new Mesh(new PlaneGeometry(6.4, 4.6), new MeshBasicMaterial({ map: glow([[0, "rgba(4,9,34,1)"], [0.45, "rgba(4,9,34,.8)"], [1, "rgba(4,9,34,0)"]]), transparent: true, depthWrite: false, opacity: small ? 0.8 : 0.5 }));
  pool.rotation.x = -Math.PI / 2; pool.position.y = 0.004; scene.add(pool);

  const key = new DirectionalLight("#ffd9a6", 2.3); key.position.set(-4.5, 6.5, 6); key.castShadow = true;
  key.shadow.mapSize.set(2048, 2048); Object.assign(key.shadow.camera, { left: -3, right: 3, top: 3.6, bottom: -2, near: 2, far: 16 }); key.shadow.bias = -0.0006; key.shadow.normalBias = 0.012; key.shadow.radius = 5;
  const rim = new DirectionalLight("#8fb0ff", 1.5); rim.position.set(5, 4, -6);
  const candle = new PointLight("#ffb066", 14, 9, 1.8); candle.position.set(2, 2, 4);
  const inside = new PointLight("#ff9a3d", 0, 6, 1.6); inside.position.set(0, 0.95, 0.25);
  scene.add(key, rim, candle, inside);

  const aura = new Sprite(new SpriteMaterial({ map: glow([[0, "rgba(255,190,110,.95)"], [0.22, "rgba(255,140,56,.45)"], [0.6, "rgba(200,70,20,.12)"], [1, "rgba(0,0,0,0)"]]), blending: AdditiveBlending, depthWrite: false, transparent: true, toneMapped: false }));
  aura.position.set(0, 1, 1); scene.add(aura);

  // Relics: the app's own panels, in thin gilt frames.
  const relics = shots.map((t, i) => {
    t.colorSpace = SRGBColorSpace; t.anisotropy = renderer.capabilities.getMaxAnisotropy();
    const a = t.image.width / t.image.height, g = new Group(), h = 2.2, w = h * a;
    const face = new Mesh(new PlaneGeometry(w, h), new MeshBasicMaterial({ map: t, toneMapped: false, transparent: true, fog: false })); face.position.z = 0.021;
    const frame = new Mesh(new BoxGeometry(w + 0.06, h + 0.06, 0.04), mats.gold.clone()); frame.material.vertexColors = false; frame.material.transparent = true;
    g.add(frame, face); g.userData = { face, frame, h }; g.visible = false; scene.add(g); return g;
  });

  const N = small ? 90 : 220, seeds = Array.from({ length: N }, () => [Math.random(), Math.random(), Math.random(), Math.random()]);
  const dustGeo = new BufferGeometry().setAttribute("position", new BufferAttribute(new Float32Array(N * 3), 3));
  const dust = new Points(dustGeo, new PointsMaterial({ size: 0.045, map: glow([[0, "rgba(255,226,170,1)"], [0.3, "rgba(255,180,90,.6)"], [1, "rgba(0,0,0,0)"]]), blending: AdditiveBlending, depthWrite: false, transparent: true, toneMapped: false }));
  dust.frustumCulled = false; scene.add(dust);

  let W = 0, H = 0, narrow = false, p = 0, target = 0, mx = 0, my = 0, cx = 0, cy = 0, visible = true, lastDoor = -1, drawn = false, stops = [];
  const beats = [...hero.querySelectorAll(".beat")], look = new Vector3(), a3 = new Vector3(), b3 = new Vector3();
  const size = () => {
    const r = canvas.parentElement.getBoundingClientRect(); W = r.width; H = r.height; narrow = matchMedia("(max-width: 760px), (max-aspect-ratio: 19/20)").matches;
    renderer.setSize(W, H, false); camera.aspect = W / H;
    const top = hero.getBoundingClientRect().top;
    stops = beats.map((el, i) => { const b = el.getBoundingClientRect(); return [b.top - top, i ? b.bottom - top - H : 0]; });
  };
  // Scroll becomes a beat number: whole numbers hold, fractions travel between two sections.
  const scroll = () => {
    const y = -hero.getBoundingClientRect().top; let v = stops.length - 1;
    for (let i = 0; i < stops.length; i++) { if (y < stops[i][0]) { v = i - 1 + clamp((y - stops[i - 1][1]) / (stops[i][0] - stops[i - 1][1])); break; } if (y <= stops[i][1]) { v = i; break; } }
    target = Math.max(0, v);
  };
  size(); scroll(); p = target;
  addEventListener("resize", () => { size(); scroll(); });
  addEventListener("scroll", scroll, { passive: true });
  addEventListener("pointermove", (e) => { if (e.pointerType !== "touch") { mx = (e.clientX / innerWidth) * 2 - 1; my = (e.clientY / innerHeight) * 2 - 1; } }, { passive: true });
  new IntersectionObserver(([e]) => { visible = e.isIntersecting; if (visible) requestAnimationFrame(frame); }).observe(hero);

  let last = 0, pending = false, slow = 0.016, count = 0;
  function pose(now, dt) {
    p += (target - p) * (1 - Math.exp(-dt * 7)); cx += (mx - cx) * (1 - Math.exp(-dt * 4)); cy += (my - cy) * (1 - Math.exp(-dt * 4));
    const go = ease(span(p, 0.12, 0.95)), open = ease(span(p, 0.2, 0.85)), t = now / 1000;
    // Each section looks at the casket from its own side.
    const yaws = [0.42, -0.34, 0.3, -0.24, 0.36], n = Math.min(yaws.length - 2, Math.floor(p)), f = ease(p - n > 1 ? 1 : p - n);
    const az = mix(yaws[n], yaws[n + 1], f) + Math.sin(t * 0.22) * 0.05 * (1 - go) + cx * 0.08;
    const squat = camera.aspect < 1.5; if (twin) twin.visible = !narrow;
    const tan = Math.tan(MathUtils.degToRad(14)), fit = (w, share) => w / (2 * tan * camera.aspect * share);
    const d0 = narrow ? Math.max(14.8, fit(3.5, 0.84)) : Math.max(10.9, fit(3.4, squat ? 0.27 : 0.42)), d1 = narrow ? Math.max(14.8, fit(3.2, 0.92)) : Math.max(13, fit(3.1, squat ? 0.28 : 0.38)), d = mix(d0, d1, go);
    look.set(0, 1.45, 0); camera.position.set(Math.sin(az) * d, mix(2.5, 2.2, go) - cy * 0.25, Math.cos(az) * d); camera.lookAt(look);
    const ox = narrow ? 0 : mix(0, 0.075, go), oy = narrow ? mix(0.12, 0.13, go) : mix(-0.125, 0, go);
    camera.setViewOffset(W, H, -W * ox, H * oy, W, H); camera.updateMatrixWorld();
    // Places a point by screen share (-1..1) at a distance in front of the camera, allowing for the view offset.
    const at = (out, sx, sy, dist) => out.set((sx - ox * 2) * tan * camera.aspect * dist, (sy - oy * 2) * tan * dist, -dist).applyMatrix4(camera.matrixWorld);
    // The name stands behind the casket, then lifts away.
    const wd = d + 2.4, ww = 2 * tan * camera.aspect * wd * (narrow ? 0.9 : 0.88); at(word.position, 0, mix(narrow ? 0.66 : 0.58, 1.7, ease(span(p, 0.05, 0.8))), wd); word.quaternion.copy(camera.quaternion); word.scale.copy(wordScale).multiplyScalar(ww); word.visible = p < 0.85;
    const a = open * 1.98; for (const c of [casket, twin]) if (c) { c.getObjectByName("doorL").rotation.y = -a; c.getObjectByName("doorR").rotation.y = a; }
    if (Math.abs(a - lastDoor) > 0.004) { renderer.shadowMap.needsUpdate = true; lastDoor = a; }
    const flick = 1 + Math.sin(t * 9.1) * 0.035 + Math.sin(t * 13.7 + 1) * 0.03 + Math.sin(t * 3.3) * 0.03;
    inside.intensity = open * 16 * flick; candle.intensity = 15 * flick; candle.position.set(cx * 3.2 + 0.6, 1.9 - cy * 1.7, 3.6);
    aura.material.opacity = open * 0.7 * flick; aura.scale.setScalar(mix(0.6, 4.6, open));
    // One panel per section: out of the doors, held beside the text, then back in.
    relics.forEach((g, i) => {
      const k = i + 1, q = k === relics.length && p >= k ? 1 : ease(p < k ? span(p, k - 0.5, k - 0.02) : 1 - span(p, k + 0.02, k + 0.5));
      g.visible = q > 0.001; if (!g.visible) return;
      const dist = narrow ? 6 : 6.4, share = narrow ? 0.52 : Math.min(0.86, 0.56 * camera.aspect), size1 = (share * 2 * tan * dist) / g.userData.h, bob = Math.sin(t * 0.8 + i * 2) * 0.012;
      at(a3, narrow ? 0 : 0.66, (narrow ? 0.4 : -0.02) + bob, dist); b3.set(0, 0.95, 0.1);
      const arc = Math.sin(q * Math.PI) * 0.35; g.position.lerpVectors(b3, a3, q); g.position.y += arc * 0.4; g.position.z += arc;
      g.quaternion.copy(camera.quaternion); g.rotateY((narrow ? 0 : -0.09) + cx * 0.08 + (1 - q) * 1.6); g.rotateX(cy * 0.05);
      g.scale.setScalar(mix(0.16, size1, q)); g.userData.face.material.opacity = g.userData.frame.material.opacity = span(q, 0, 0.1);
    });
    // embers
    const pos = dustGeo.attributes.position;
    seeds.forEach(([a1, b1, c1, d1], i) => { const life = (t * (0.035 + 0.05 * d1) + a1) % 1, r = 0.25 + life * (0.8 + 2.4 * c1), th = b1 * 6.283 + t * 0.12; pos.setXYZ(i, Math.cos(th) * r, 0.5 + life * 3.1, 0.9 + Math.sin(th) * r * 0.7); });
    pos.needsUpdate = true; dust.material.opacity = 0.16 + open * 0.75;
  }
  function frame(now) {
    if (pending || !visible) return; pending = true;
    const raw = (now - last) / 1000 || 0.016, dt = Math.min(0.05, raw); last = now; pose(now, dt); renderer.render(scene, camera);
    // Slower graphics: drop resolution first, then the reflection.
    if (drawn && raw < 0.2) { slow = slow * 0.95 + raw * 0.05; if (++count > 60 && slow > 0.024) { count = 0; slow = 0.016; if (renderer.getPixelRatio() > 1) renderer.setPixelRatio(1); else if (twin) { scene.remove(twin); twin = null; } else if (renderer.getPixelRatio() > 0.7) renderer.setPixelRatio(0.7); } }
    if (!drawn) { drawn = true; hero.classList.add("is-live"); }
    requestAnimationFrame((n) => { pending = false; frame(n); });
  }
  await renderer.compileAsync(scene, camera);
  requestAnimationFrame(frame);
  canvas.addEventListener("webglcontextlost", () => hero.classList.remove("is-live", "is-armed"));
}

if (canvas && !still.matches && !navigator.connection?.saveData) {
  hero.classList.add("is-armed");
  start().catch((e) => { console.warn("Reliquary opening: showing the still instead.", e); hero.classList.remove("is-armed", "is-live"); });
}
