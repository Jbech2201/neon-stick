import * as THREE from "three";
import { EffectComposer } from "three/addons/postprocessing/EffectComposer.js";
import { RenderPass } from "three/addons/postprocessing/RenderPass.js";
import { UnrealBloomPass } from "three/addons/postprocessing/UnrealBloomPass.js";
import { OutputPass } from "three/addons/postprocessing/OutputPass.js";

const canvas = document.getElementById("view");
const overlay = document.getElementById("overlay");
const banner = document.getElementById("banner");
const scoreEl = document.getElementById("score");
const waveEl = document.getElementById("wave");
const comboEl = document.getElementById("combo");
const bestEl = document.getElementById("best");
const hpFill = document.getElementById("hpFill");
const boostFill = document.getElementById("boostFill");
const stickPill = document.getElementById("stickPill");
const buffPill = document.getElementById("buffPill");
const qr = document.getElementById("qr");
const stickUrl = document.getElementById("stickUrl");
const playBtn = document.getElementById("playBtn");

const keys = new Set();
const mouse = { x: 0, y: 0, down: false, inside: false };
let wantStart = false;
let lastPhase = -1;
let latest = null;
let audioCtx = null;

const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
renderer.setSize(window.innerWidth, window.innerHeight);
renderer.toneMapping = THREE.ACESFilmicToneMapping;
renderer.toneMappingExposure = 1.05;
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = THREE.PCFShadowMap;

const scene = new THREE.Scene();
scene.background = new THREE.Color(0x05070d);
scene.fog = new THREE.FogExp2(0x05070d, 0.018);

const camera = new THREE.PerspectiveCamera(58, window.innerWidth / window.innerHeight, 0.1, 240);
camera.position.set(0, 22, 26);

const hemi = new THREE.HemisphereLight(0x7ad7ff, 0x120818, 0.55);
scene.add(hemi);
const sun = new THREE.DirectionalLight(0xb9f6ff, 1.6);
sun.position.set(12, 28, 10);
sun.castShadow = true;
sun.shadow.mapSize.set(1024, 1024);
sun.shadow.camera.left = -50;
sun.shadow.camera.right = 50;
sun.shadow.camera.top = 50;
sun.shadow.camera.bottom = -50;
scene.add(sun);
const magLight = new THREE.PointLight(0xff3cac, 80, 70, 2);
magLight.position.set(-10, 8, -6);
scene.add(magLight);
const cyanLight = new THREE.PointLight(0x3cf0ff, 90, 70, 2);
cyanLight.position.set(10, 8, 8);
scene.add(cyanLight);

const composer = new EffectComposer(renderer);
composer.addPass(new RenderPass(scene, camera));
const bloom = new UnrealBloomPass(new THREE.Vector2(window.innerWidth, window.innerHeight), 0.62, 0.42, 0.28);
composer.addPass(bloom);
composer.addPass(new OutputPass());

const floor = new THREE.Mesh(
  new THREE.CircleGeometry(46, 80),
  new THREE.MeshStandardMaterial({ color: 0x0a1220, metalness: 0.35, roughness: 0.55 }),
);
floor.rotation.x = -Math.PI / 2;
floor.receiveShadow = true;
scene.add(floor);

const grid = new THREE.GridHelper(84, 42, 0x1d6f86, 0x123044);
grid.position.y = 0.02;
scene.add(grid);

const ring = new THREE.Mesh(
  new THREE.TorusGeometry(42.2, 0.18, 10, 80),
  new THREE.MeshStandardMaterial({ color: 0x111111, emissive: 0x3cf0ff, emissiveIntensity: 2.4 }),
);
ring.rotation.x = Math.PI / 2;
ring.position.y = 0.2;
scene.add(ring);

const stars = new THREE.Points(
  new THREE.BufferGeometry(),
  new THREE.PointsMaterial({ color: 0x9fefff, size: 0.18, transparent: true, opacity: 0.8 }),
);
{
  const n = 700;
  const pos = new Float32Array(n * 3);
  for (let i = 0; i < n; i++) {
    pos[i * 3] = (Math.random() - 0.5) * 180;
    pos[i * 3 + 1] = 8 + Math.random() * 50;
    pos[i * 3 + 2] = (Math.random() - 0.5) * 180;
  }
  stars.geometry.setAttribute("position", new THREE.BufferAttribute(pos, 3));
}
scene.add(stars);

const pillarGroup = new THREE.Group();
scene.add(pillarGroup);

function makeCraft() {
  const g = new THREE.Group();
  const body = new THREE.Mesh(
    new THREE.ConeGeometry(0.85, 2.6, 6),
    new THREE.MeshStandardMaterial({ color: 0x102030, metalness: 0.7, roughness: 0.25, emissive: 0x123344, emissiveIntensity: 0.4 }),
  );
  body.rotation.x = Math.PI / 2;
  body.castShadow = true;
  const wing = new THREE.Mesh(
    new THREE.BoxGeometry(2.6, 0.12, 0.7),
    new THREE.MeshStandardMaterial({ color: 0x163044, metalness: 0.6, roughness: 0.3, emissive: 0x3cf0ff, emissiveIntensity: 0.35 }),
  );
  wing.position.z = 0.2;
  const core = new THREE.Mesh(
    new THREE.SphereGeometry(0.28, 16, 12),
    new THREE.MeshStandardMaterial({ color: 0x111111, emissive: 0x3cf0ff, emissiveIntensity: 3 }),
  );
  core.position.set(0, 0.28, 0.1);
  const engine = new THREE.Mesh(
    new THREE.SphereGeometry(0.22, 12, 10),
    new THREE.MeshStandardMaterial({ color: 0x111111, emissive: 0xff3cac, emissiveIntensity: 3.2 }),
  );
  engine.position.set(0, 0, 1.25);
  g.add(body, wing, core, engine);
  g.scale.setScalar(1.35);
  g.userData.engine = engine;
  return g;
}

const playerMesh = makeCraft();
scene.add(playerMesh);

const enemyMeshes = new Map();
const shotMeshes = new Map();
const pickupMeshes = new Map();
const fxPool = [];

function enemyMesh(kind) {
  const color = kind === 2 ? 0xff8a3c : kind === 1 ? 0xff3cac : 0x7dffb3;
  const geo = kind === 2 ? new THREE.OctahedronGeometry(1.35, 0) : new THREE.IcosahedronGeometry(kind === 1 ? 0.95 : 0.8, 0);
  const mesh = new THREE.Mesh(
    geo,
    new THREE.MeshStandardMaterial({ color: 0x101018, metalness: 0.5, roughness: 0.3, emissive: color, emissiveIntensity: 1.4 }),
  );
  mesh.castShadow = true;
  return mesh;
}

function shotMesh(friendly) {
  return new THREE.Mesh(
    new THREE.CapsuleGeometry(0.12, 0.7, 4, 8),
    new THREE.MeshStandardMaterial({
      color: 0x111111,
      emissive: friendly ? 0x3cf0ff : 0xff3cac,
      emissiveIntensity: 3.4,
    }),
  );
}

function pickupMesh(kind) {
  const colors = [0xffe566, 0x7dffb3, 0x3cf0ff, 0xff3cac];
  const mesh = new THREE.Mesh(
    new THREE.TorusGeometry(0.45, 0.16, 10, 18),
    new THREE.MeshStandardMaterial({ color: 0x111111, emissive: colors[kind] || 0xffffff, emissiveIntensity: 2.6 }),
  );
  return mesh;
}

function burst(x, z, color) {
  const geo = new THREE.BufferGeometry();
  const n = 18;
  const pos = new Float32Array(n * 3);
  const vel = [];
  for (let i = 0; i < n; i++) {
    pos[i * 3] = x;
    pos[i * 3 + 1] = 1;
    pos[i * 3 + 2] = z;
    vel.push([(Math.random() - 0.5) * 10, Math.random() * 8, (Math.random() - 0.5) * 10]);
  }
  geo.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  const pts = new THREE.Points(geo, new THREE.PointsMaterial({ color, size: 0.28, transparent: true }));
  scene.add(pts);
  fxPool.push({ pts, vel, life: 0.45 });
}

function beep(freq, dur, type = "square", gain = 0.03) {
  try {
    audioCtx ??= new AudioContext();
    const o = audioCtx.createOscillator();
    const g = audioCtx.createGain();
    o.type = type;
    o.frequency.value = freq;
    g.gain.value = gain;
    o.connect(g).connect(audioCtx.destination);
    o.start();
    g.gain.exponentialRampToValueAtTime(0.0001, audioCtx.currentTime + dur);
    o.stop(audioCtx.currentTime + dur);
  } catch {}
}

function showBanner(text) {
  banner.textContent = text;
  banner.classList.remove("hidden");
  clearTimeout(showBanner.tid);
  showBanner.tid = setTimeout(() => banner.classList.add("hidden"), 1400);
}

function setOverlay(phase) {
  overlay.style.display = phase === 0 || phase === 3 ? "grid" : "none";
  if (phase === 3) {
    overlay.querySelector("h1").textContent = "HANCUR";
    overlay.querySelector(".lead").textContent = "Tekan START di HP, Enter, atau tombol di bawah untuk ulang.";
    playBtn.textContent = "MAIN LAGI";
  } else if (phase === 0) {
    overlay.querySelector("h1").textContent = "NEON STICK";
    overlay.querySelector(".lead").textContent = "Arena hover twin-stick. Laptop jadi layar, HP jadi stik analog.";
    playBtn.textContent = "MAIN DI LAPTOP";
  }
}

function syncMap(map, items, make, update) {
  const seen = new Set();
  for (const item of items) {
    seen.add(item.id);
    let mesh = map.get(item.id);
    if (!mesh) {
      mesh = make(item);
      map.set(item.id, mesh);
      scene.add(mesh);
    }
    update(mesh, item);
  }
  for (const [id, mesh] of map) {
    if (!seen.has(id)) {
      scene.remove(mesh);
      mesh.geometry.dispose();
      mesh.material.dispose();
      map.delete(id);
    }
  }
}

function applyState(state) {
  latest = state;
  scoreEl.textContent = state.score;
  waveEl.textContent = state.wave;
  comboEl.textContent = `x${Math.max(1, state.combo)}`;
  bestEl.textContent = state.best;
  hpFill.style.transform = `scaleX(${Math.max(0, state.player.hp / state.player.max_hp)})`;
  boostFill.style.transform = `scaleX(${state.player.boost})`;
  stickPill.textContent = state.stick ? "STICK ON" : "STICK OFF";
  stickPill.className = `pill ${state.stick ? "on" : "off"}`;

  const buffs = [];
  if (state.player.rapid > 0) buffs.push("RAPID");
  if (state.player.shield > 0) buffs.push("SHIELD");
  buffPill.textContent = buffs.join(" · ");
  buffPill.classList.toggle("hidden", buffs.length === 0);

  if (state.phase !== lastPhase) {
    if (state.phase === 1) showBanner(`WAVE ${state.wave}`);
    if (state.phase === 2) showBanner("CLEAR");
    if (state.phase === 3) {
      showBanner("GAME OVER");
      beep(90, 0.4, "sawtooth", 0.05);
    }
    setOverlay(state.phase);
    lastPhase = state.phase;
  }

  if (pillarGroup.children.length === 0) {
    for (const p of state.pillars) {
      const mesh = new THREE.Mesh(
        new THREE.BoxGeometry(p.w, p.h, p.d),
        new THREE.MeshStandardMaterial({
          color: 0x101826,
          metalness: 0.45,
          roughness: 0.4,
          emissive: 0x1a3a55,
          emissiveIntensity: 0.35,
        }),
      );
      mesh.position.set(p.x, p.h / 2, p.z);
      mesh.castShadow = true;
      mesh.receiveShadow = true;
      const edge = new THREE.LineSegments(
        new THREE.EdgesGeometry(mesh.geometry),
        new THREE.LineBasicMaterial({ color: 0x3cf0ff }),
      );
      mesh.add(edge);
      pillarGroup.add(mesh);
    }
  }

  playerMesh.position.set(state.player.x, 1.05 + Math.sin(performance.now() / 180) * 0.08, state.player.z);
  playerMesh.rotation.y = state.player.yaw;
  playerMesh.visible = true;
  playerMesh.rotation.z = state.player.alive ? 0 : 0.9;
  playerMesh.userData.engine.material.emissiveIntensity = 2.2 + state.player.boost * 2;
  playerMesh.traverse((o) => {
    if (o.isMesh && o.material && o.material.emissive) {
      o.material.transparent = true;
      o.material.opacity = state.player.invuln > 0 ? 0.55 + Math.sin(performance.now() / 40) * 0.25 : 1;
    }
  });

  syncMap(
    enemyMeshes,
    state.enemies,
    (e) => enemyMesh(e.kind),
    (mesh, e) => {
      mesh.position.set(e.x, e.kind === 2 ? 1.5 : 1.15, e.z);
      mesh.rotation.y = e.yaw;
      mesh.rotation.x += 0.03;
    },
  );
  syncMap(
    shotMeshes,
    state.shots,
    (s) => shotMesh(s.friendly),
    (mesh, s) => {
      mesh.position.set(s.x, 1.05, s.z);
      mesh.rotation.y = s.yaw;
      mesh.rotation.x = Math.PI / 2;
    },
  );
  syncMap(
    pickupMeshes,
    state.pickups,
    (p) => pickupMesh(p.kind),
    (mesh, p) => {
      mesh.position.set(p.x, 1.1 + Math.sin(performance.now() / 200 + p.id) * 0.2, p.z);
      mesh.rotation.y += 0.05;
    },
  );

  for (const fx of state.fx) {
    if (fx.kind === 1) beep(620, 0.05, "square", 0.02);
    if (fx.kind === 2) {
      burst(fx.x, fx.z, 0xffe566);
      beep(180, 0.12, "sawtooth", 0.04);
    }
    if (fx.kind === 3) beep(240, 0.08, "triangle", 0.03);
    if (fx.kind === 5) beep(880, 0.08, "sine", 0.03);
    if (fx.kind === 6) beep(110, 0.1, "square", 0.04);
  }
}

function localInput() {
  let lx = 0;
  let ly = 0;
  if (keys.has("KeyA") || keys.has("ArrowLeft")) lx -= 1;
  if (keys.has("KeyD") || keys.has("ArrowRight")) lx += 1;
  if (keys.has("KeyW") || keys.has("ArrowUp")) ly += 1;
  if (keys.has("KeyS") || keys.has("ArrowDown")) ly -= 1;

  let rx = 0;
  let ry = 0;
  if (mouse.inside && latest) {
    const ndc = new THREE.Vector2((mouse.x / window.innerWidth) * 2 - 1, -(mouse.y / window.innerHeight) * 2 + 1);
    const ray = new THREE.Raycaster();
    ray.setFromCamera(ndc, camera);
    const hit = new THREE.Vector3();
    ray.ray.intersectPlane(new THREE.Plane(new THREE.Vector3(0, 1, 0), 0), hit);
    if (hit) {
      const dx = hit.x - latest.player.x;
      const dz = hit.z - latest.player.z;
      const mag = Math.hypot(dx, dz) || 1;
      rx = dx / mag;
      ry = -dz / mag;
    }
  }

  return {
    t: "i",
    lx,
    ly,
    rx,
    ry,
    b: keys.has("ShiftLeft") || keys.has("ShiftRight") ? 1 : 0,
    d: keys.has("Space") ? 1 : 0,
    f: mouse.down || keys.has("KeyJ") ? 1 : 0,
    s: wantStart || keys.has("Enter") ? 1 : 0,
  };
}

function connect() {
  const proto = location.protocol === "https:" ? "wss" : "ws";
  const ws = new WebSocket(`${proto}://${location.host}/ws`);
  ws.addEventListener("open", () => {
    ws.send(JSON.stringify({ t: "hello", role: "game" }));
  });
  ws.addEventListener("message", (ev) => {
    const msg = JSON.parse(ev.data);
    if (msg.t === "hello") {
      stickUrl.textContent = msg.stick;
      stickUrl.href = msg.stick;
      qr.src = `/qr.svg?u=${encodeURIComponent(msg.stick)}`;
      return;
    }
    if (msg.player) applyState(msg);
  });
  ws.addEventListener("close", () => setTimeout(connect, 700));
  setInterval(() => {
    if (ws.readyState === 1) ws.send(JSON.stringify(localInput()));
    wantStart = false;
  }, 33);
}

playBtn.addEventListener("click", () => {
  wantStart = true;
  audioCtx ??= new AudioContext();
});

window.addEventListener("keydown", (e) => {
  keys.add(e.code);
  if (e.code === "Enter") wantStart = true;
  if (["Space", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"].includes(e.code)) e.preventDefault();
});
window.addEventListener("keyup", (e) => keys.delete(e.code));
window.addEventListener("mousemove", (e) => {
  mouse.x = e.clientX;
  mouse.y = e.clientY;
  mouse.inside = true;
});
window.addEventListener("mousedown", () => {
  mouse.down = true;
});
window.addEventListener("mouseup", () => {
  mouse.down = false;
});
window.addEventListener("resize", () => {
  camera.aspect = window.innerWidth / window.innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(window.innerWidth, window.innerHeight);
  composer.setSize(window.innerWidth, window.innerHeight);
});

const timer = new THREE.Timer();
timer.connect(document);
const camTarget = new THREE.Vector3();
const camPos = new THREE.Vector3();

renderer.setAnimationLoop(() => {
  timer.update();
  const dt = timer.getDelta();
  stars.rotation.y += dt * 0.02;
  ring.rotation.z += dt * 0.15;

  if (latest) {
    camTarget.set(latest.player.x, 0, latest.player.z);
    camPos.set(latest.player.x, 20, latest.player.z + 22);
    camera.position.lerp(camPos, 1 - Math.pow(0.0002, dt));
    camera.lookAt(camTarget.x, 0.8, camTarget.z);
  }

  for (let i = fxPool.length - 1; i >= 0; i--) {
    const fx = fxPool[i];
    fx.life -= dt;
    const arr = fx.pts.geometry.attributes.position.array;
    for (let p = 0; p < fx.vel.length; p++) {
      arr[p * 3] += fx.vel[p][0] * dt;
      arr[p * 3 + 1] += fx.vel[p][1] * dt;
      arr[p * 3 + 2] += fx.vel[p][2] * dt;
      fx.vel[p][1] -= 12 * dt;
    }
    fx.pts.geometry.attributes.position.needsUpdate = true;
    fx.pts.material.opacity = Math.max(0, fx.life * 2);
    if (fx.life <= 0) {
      scene.remove(fx.pts);
      fx.pts.geometry.dispose();
      fx.pts.material.dispose();
      fxPool.splice(i, 1);
    }
  }

  composer.render();
});

connect();
fetch("/api/info")
  .then((r) => r.json())
  .then((info) => {
    stickUrl.textContent = info.stick;
    stickUrl.href = info.stick;
    qr.src = `/qr.svg?u=${encodeURIComponent(info.stick)}`;
  })
  .catch(() => {});
