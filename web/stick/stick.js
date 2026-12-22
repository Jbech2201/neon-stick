const statusEl = document.getElementById("status");
const hpEl = document.getElementById("hp");
const scoreEl = document.getElementById("score");
const waveEl = document.getElementById("wave");

const input = {
  lx: 0, ly: 0, rx: 0, ry: 0,
  boost: false, dash: false, fire: false, start: false,
};

function bindPad(padId, knobId, onMove) {
  const pad = document.getElementById(padId);
  const knob = document.getElementById(knobId);
  const base = pad.querySelector(".base");
  let pid = null;

  function setKnob(nx, ny) {
    knob.style.transform = `translate(calc(-50% + ${nx * 42}px), calc(-50% + ${ny * 42}px))`;
  }

  function read(ev) {
    const r = base.getBoundingClientRect();
    const cx = r.left + r.width / 2;
    const cy = r.top + r.height / 2;
    let dx = (ev.clientX - cx) / (r.width * 0.42);
    let dy = (ev.clientY - cy) / (r.height * 0.42);
    const mag = Math.hypot(dx, dy);
    if (mag > 1) {
      dx /= mag;
      dy /= mag;
    }
    setKnob(dx, dy);
    onMove(dx, -dy, Math.hypot(dx, dy));
  }

  function end() {
    pid = null;
    setKnob(0, 0);
    onMove(0, 0, 0);
  }

  base.addEventListener("pointerdown", (ev) => {
    pid = ev.pointerId;
    base.setPointerCapture(pid);
    read(ev);
    if (navigator.vibrate) navigator.vibrate(8);
  });
  base.addEventListener("pointermove", (ev) => {
    if (pid === ev.pointerId) read(ev);
  });
  base.addEventListener("pointerup", end);
  base.addEventListener("pointercancel", end);
}

bindPad("leftPad", "leftKnob", (x, y) => {
  input.lx = x;
  input.ly = y;
});
bindPad("rightPad", "rightKnob", (x, y, mag) => {
  input.rx = x;
  input.ry = y;
  input.fire = mag > 0.42;
});

function hold(id, key) {
  const el = document.getElementById(id);
  const on = (v) => {
    input[key] = v;
    if (v && navigator.vibrate) navigator.vibrate(12);
  };
  el.addEventListener("pointerdown", (e) => {
    e.preventDefault();
    on(true);
  });
  el.addEventListener("pointerup", () => on(false));
  el.addEventListener("pointerleave", () => on(false));
  el.addEventListener("pointercancel", () => on(false));
}
hold("boostBtn", "boost");
hold("dashBtn", "dash");
hold("startBtn", "start");

let ws;
function send() {
  if (!ws || ws.readyState !== 1) return;
  ws.send(JSON.stringify({
    t: "i",
    lx: input.lx,
    ly: input.ly,
    rx: input.rx,
    ry: input.ry,
    b: input.boost ? 1 : 0,
    d: input.dash ? 1 : 0,
    f: input.fire ? 1 : 0,
    s: input.start ? 1 : 0,
  }));
}

function connect() {
  const proto = location.protocol === "https:" ? "wss" : "ws";
  ws = new WebSocket(`${proto}://${location.host}/ws`);
  ws.addEventListener("open", () => {
    statusEl.textContent = "terhubung";
    ws.send(JSON.stringify({ t: "hello", role: "stick" }));
  });
  ws.addEventListener("message", (ev) => {
    const msg = JSON.parse(ev.data);
    if (msg.player) {
      hpEl.textContent = `HP ${Math.ceil(msg.player.hp)}`;
      scoreEl.textContent = `SKOR ${msg.score}`;
      waveEl.textContent = `WAVE ${msg.wave}`;
    }
  });
  ws.addEventListener("close", () => {
    statusEl.textContent = "putus, nyambung lagi...";
    setTimeout(connect, 700);
  });
}

setInterval(send, 33);
connect();

if (navigator.wakeLock) {
  navigator.wakeLock.request("screen").catch(() => {});
}
document.body.addEventListener("touchmove", (e) => e.preventDefault(), { passive: false });
