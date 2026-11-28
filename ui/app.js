// sweeper dashboard. Vanilla ES module: no build step, no frameworks, no third-party requests.
// Icon paths are Phosphor Icons (MIT), copied verbatim from @phosphor-icons/core (regular weight).

const ICONS = {
  refresh: "M240,56v48a8,8,0,0,1-8,8H184a8,8,0,0,1,0-16H211.4L184.81,71.64l-.25-.24a80,80,0,1,0-1.67,114.78,8,8,0,0,1,11,11.63A95.44,95.44,0,0,1,128,224h-1.32A96,96,0,1,1,195.75,60L224,85.8V56a8,8,0,1,1,16,0Z",
  x: "M205.66,194.34a8,8,0,0,1-11.32,11.32L128,139.31,61.66,205.66a8,8,0,0,1-11.32-11.32L116.69,128,50.34,61.66A8,8,0,0,1,61.66,50.34L128,116.69l66.34-66.35a8,8,0,0,1,11.32,11.32L139.31,128Z",
  search: "M229.66,218.34l-50.07-50.06a88.11,88.11,0,1,0-11.31,11.31l50.06,50.07a8,8,0,0,0,11.32-11.32ZM40,112a72,72,0,1,1,72,72A72.08,72.08,0,0,1,40,112Z",
  plus: "M224,128a8,8,0,0,1-8,8H136v80a8,8,0,0,1-16,0V136H40a8,8,0,0,1,0-16h80V40a8,8,0,0,1,16,0v80h80A8,8,0,0,1,224,128Z",
  warning: "M128,24A104,104,0,1,0,232,128,104.11,104.11,0,0,0,128,24Zm0,192a88,88,0,1,1,88-88A88.1,88.1,0,0,1,128,216Zm-8-80V80a8,8,0,0,1,16,0v56a8,8,0,0,1-16,0Zm20,36a12,12,0,1,1-12-12A12,12,0,0,1,140,172Z",
  discord: "M104,140a12,12,0,1,1-12-12A12,12,0,0,1,104,140Zm60-12a12,12,0,1,0,12,12A12,12,0,0,0,164,128Zm74.45,64.9-67,29.71a16.17,16.17,0,0,1-21.71-9.1l-8.11-22q-6.72.45-13.63.46t-13.63-.46l-8.11,22a16.18,16.18,0,0,1-21.71,9.1l-67-29.71a15.93,15.93,0,0,1-9.06-18.51L38,58A16.07,16.07,0,0,1,51,46.14l36.06-5.93a16.22,16.22,0,0,1,18.26,11.88l3.26,12.84Q118.11,64,128,64t19.4.93l3.26-12.84a16.21,16.21,0,0,1,18.26-11.88L205,46.14A16.07,16.07,0,0,1,218,58l29.53,116.38A15.93,15.93,0,0,1,238.45,192.9ZM232,178.28,202.47,62s0,0-.08,0L166.33,56a.17.17,0,0,0-.17,0l-2.83,11.14c5,.94,10,2.06,14.83,3.42A8,8,0,0,1,176,86.31a8.09,8.09,0,0,1-2.16-.3A172.25,172.25,0,0,0,128,80a172.25,172.25,0,0,0-45.84,6,8,8,0,1,1-4.32-15.4c4.82-1.36,9.78-2.48,14.82-3.42L89.83,56s0,0-.12,0h0L53.61,61.93a.17.17,0,0,0-.09,0L24,178.33,91,208a.23.23,0,0,0,.22,0L98,189.72a173.2,173.2,0,0,1-20.14-4.32A8,8,0,0,1,82.16,170,171.85,171.85,0,0,0,128,176a171.85,171.85,0,0,0,45.84-6,8,8,0,0,1,4.32,15.41A173.2,173.2,0,0,1,158,189.72L164.75,208a.22.22,0,0,0,.21,0Z",
  drop: "M240,128v64a8,8,0,0,1-8,8H168a8,8,0,0,1,0-16h44.69L136,107.31l-34.34,34.35a8,8,0,0,1-11.32,0l-72-72A8,8,0,0,1,29.66,58.34L96,124.69l34.34-34.35a8,8,0,0,1,11.32,0L224,172.69V128a8,8,0,0,1,16,0Z",
  box: "M223.68,66.15,135.68,18a15.88,15.88,0,0,0-15.36,0l-88,48.17a16,16,0,0,0-8.32,14v95.64a16,16,0,0,0,8.32,14l88,48.17a15.88,15.88,0,0,0,15.36,0l88-48.17a16,16,0,0,0,8.32-14V80.18A16,16,0,0,0,223.68,66.15ZM128,32l80.34,44-29.77,16.3-80.35-44ZM128,120,47.66,76l33.9-18.56,80.34,44ZM40,90l80,43.78v85.79L40,175.82Zm176,85.78h0l-80,43.79V133.82l32-17.51V152a8,8,0,0,0,16,0V107.55L216,90v85.77Z",
  crosshair: "M128,24A104,104,0,1,0,232,128,104.11,104.11,0,0,0,128,24Zm8,191.63V184a8,8,0,0,0-16,0v31.63A88.13,88.13,0,0,1,40.37,136H72a8,8,0,0,0,0-16H40.37A88.13,88.13,0,0,1,120,40.37V72a8,8,0,0,0,16,0V40.37A88.13,88.13,0,0,1,215.63,120H184a8,8,0,0,0,0,16h31.63A88.13,88.13,0,0,1,136,215.63Z",
};

const SVG_NS = "http://www.w3.org/2000/svg";
const $ = (sel, root = document) => root.querySelector(sel);
const reduceMotion = matchMedia("(prefers-reduced-motion: reduce)");
const RECENT_SECS = 72 * 3600;

function icon(name, cls = "icon") {
  const svg = document.createElementNS(SVG_NS, "svg");
  svg.setAttribute("viewBox", "0 0 256 256");
  svg.setAttribute("class", cls);
  svg.setAttribute("aria-hidden", "true");
  svg.setAttribute("fill", "currentColor");
  const path = document.createElementNS(SVG_NS, "path");
  path.setAttribute("d", ICONS[name]);
  svg.append(path);
  return svg;
}

// Tiny element builder. Text always goes through text nodes, never innerHTML.
function h(tag, props = {}, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (v == null || v === false) continue;
    if (k === "class") el.className = v;
    else if (k === "text") el.textContent = String(v);
    else if (k === "on") for (const [ev, fn] of Object.entries(v)) el.addEventListener(ev, fn);
    else el.setAttribute(k, v === true ? "" : String(v));
  }
  for (const kid of kids.flat()) {
    if (kid == null || kid === false) continue;
    el.append(kid instanceof Node ? kid : document.createTextNode(String(kid)));
  }
  return el;
}

const isHttp = (u) => typeof u === "string" && /^https?:\/\//i.test(u);
const extLink = (href, cls, ...kids) =>
  h("a", { class: cls, href: isHttp(href) ? href : null, target: "_blank", rel: "noopener noreferrer" }, ...kids);

// ---------- formatting ----------
const ui = {
  snap: null,
  sig: "",
  skew: 0,
  busy: false,
  offline: false,
  first: true,
  pollTimer: 0,
  seenAlerts: new Set(),
  cards: new Map(),
  filters: { q: "", stores: new Set(), deals: false, instock: false, watch: null, sort: "best" },
};

const nowSec = () => Date.now() / 1000 + ui.skew;

function money(c) {
  const neg = c < 0;
  c = Math.abs(c);
  const d = Math.floor(c / 100);
  const r = c % 100;
  return `${neg ? "-" : ""}$${d.toLocaleString("en-US")}${r ? "." + String(r).padStart(2, "0") : ""}`;
}
const moneyFull = (c) => "$" + (c / 100).toLocaleString("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 });

function ago(t) {
  const s = Math.max(0, nowSec() - t);
  if (s < 45) return "just now";
  if (s < 3600) return `${Math.round(s / 60)}m ago`;
  if (s < 86400) return `${Math.round(s / 3600)}h ago`;
  const d = Math.round(s / 86400);
  return d === 1 ? "yesterday" : `${d}d ago`;
}

function clock(t) {
  const d = new Date(t * 1000);
  const hm = d.toLocaleTimeString("en-US", { hour: "numeric", minute: "2-digit" });
  if (d.toDateString() === new Date().toDateString()) return hm;
  return `${d.toLocaleDateString("en-US", { month: "short", day: "numeric" })}, ${hm}`;
}

function countdown(sec) {
  sec = Math.max(0, Math.round(sec));
  return `${Math.floor(sec / 60)}:${String(sec % 60).padStart(2, "0")}`;
}

const plural = (n, one, many = one + "s") => `${n.toLocaleString("en-US")} ${n === 1 ? one : many}`;

function hash01(str) {
  let x = 2166136261;
  for (let i = 0; i < str.length; i++) {
    x ^= str.charCodeAt(i);
    x = Math.imul(x, 16777619);
  }
  return ((x >>> 0) % 100000) / 100000;
}

// Shopify's image CDN resizes on request; smaller images keep the grid snappy.
function sizedImage(src, width) {
  try {
    const u = new URL(src);
    if (u.protocol !== "https:") return null;
    u.searchParams.set("width", String(width));
    return u.toString();
  } catch {
    return null;
  }
}

// ---------- API ----------
async function api(path, { method = "GET", body } = {}) {
  const headers = { accept: "application/json" };
  if (method !== "GET") headers["x-sweeper"] = "1";
  if (body !== undefined) headers["content-type"] = "application/json";
  const res = await fetch(path, { method, headers, body: body === undefined ? undefined : JSON.stringify(body) });
  let data = null;
  try {
    data = await res.json();
  } catch {
    // non-JSON error body
  }
  if (!res.ok) throw new Error((data && data.error) || `Request failed (${res.status})`);
  return data;
}

// ---------- radar ----------
class Radar {
  constructor(canvas, tip) {
    this.c = canvas;
    this.tip = tip;
    this.g = canvas.getContext("2d");
    this.products = [];
    this.storeNames = [];
    this.sectors = [];
    this.blips = [];
    this.focus = null;
    this.hover = null;
    this.sweeping = false;
    this.angle = -Math.PI / 2;
    this.speed = (2 * Math.PI) / 7;
    this.target = this.speed;
    this.last = performance.now();
    this.dirty = true;
    this.onPick = null;
    this.resize();
    new ResizeObserver(() => this.resize()).observe(canvas);
    canvas.addEventListener("pointermove", (e) => this.pointer(e));
    canvas.addEventListener("pointerleave", () => this.setHover(null));
    canvas.addEventListener("click", () => this.hover && this.onPick && this.onPick(this.hover.p));
    requestAnimationFrame((t) => this.frame(t));
  }

  resize() {
    const size = Math.max(200, Math.round(this.c.getBoundingClientRect().width));
    const dpr = Math.min(2, window.devicePixelRatio || 1);
    if (size === this.size && dpr === this.dpr) return;
    this.size = size;
    this.dpr = dpr;
    this.c.width = size * dpr;
    this.c.height = size * dpr;
    this.cx = size / 2;
    this.cy = size / 2;
    this.R = size / 2 - 28;
    this.layout();
    this.paintStatic();
  }

  setSweeping(on) {
    this.sweeping = on;
    this.target = (2 * Math.PI) / (on ? 1.1 : 7);
  }

  setFocus(watchId) {
    this.focus = watchId;
    this.dirty = true;
  }

  setData(products, stores) {
    this.products = products;
    this.storeNames = stores.map((s) => s.name);
    this.layout();
    this.paintStatic();
  }

  layout() {
    if (!this.R) return;
    // Sector size follows how much each store has on the scope, with a floor so small stores stay readable.
    const counts = {};
    for (const p of this.products) counts[p.store] = (counts[p.store] || 0) + 1;
    const names = this.storeNames.filter((n) => counts[n]);
    const TAU = Math.PI * 2;
    const floor = Math.min(TAU / Math.max(1, names.length), (55 * Math.PI) / 180);
    const weights = names.map((n) => Math.sqrt(counts[n]));
    const wsum = weights.reduce((a, b) => a + b, 0) || 1;
    let spans = weights.map((w) => Math.max(floor, (w / wsum) * TAU));
    const scale = TAU / (spans.reduce((a, b) => a + b, 0) || 1);
    spans = spans.map((s) => s * scale);
    let start = -Math.PI / 2;
    this.sectors = names.map((name, i) => {
      const s = { name, start, span: spans[i] };
      start += spans[i];
      return s;
    });
    const ceiling = {};
    for (const p of this.products) {
      if (p.cap_cents == null) ceiling[p.store] = Math.max(ceiling[p.store] || 0, p.min_price_cents);
    }
    const now = nowSec();
    this.blips = this.products.map((p) => {
      const sec = this.sectors.find((s) => s.name === p.store) || { start: -Math.PI / 2, span: 2 * Math.PI };
      const ang = sec.start + sec.span * (0.1 + 0.8 * hash01(p.id));
      // Distance from center = price against the cap. The dashed ring is the cap itself.
      const ratio = p.cap_cents ? p.min_price_cents / p.cap_cents : 0.2 + 0.7 * (p.min_price_cents / (ceiling[p.store] || 1));
      // Square root spreads cheap items out instead of piling them on the center.
      const r = (Math.sqrt(Math.min(Math.max(ratio, 0.03), 1.55) / 1.6) + (hash01(p.id + "~") - 0.5) * 0.035) * this.R;
      return {
        p,
        ang,
        x: this.cx + Math.cos(ang) * r,
        y: this.cy + Math.sin(ang) * r,
        kind: p.deals ? "deal" : p.in_stock ? "stock" : "out",
        recent: p.last_change_at != null && now - p.last_change_at < 24 * 3600,
        phase: hash01(p.id + "*"),
      };
    });
    this.dirty = true;
  }

  paintStatic() {
    if (!this.size) return;
    const { size, dpr, cx, cy, R } = this;
    const off = this.static || (this.static = document.createElement("canvas"));
    off.width = size * dpr;
    off.height = size * dpr;
    const g = off.getContext("2d");
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    g.clearRect(0, 0, size, size);

    const face = g.createRadialGradient(cx, cy, 0, cx, cy, R);
    face.addColorStop(0, "rgba(30, 42, 37, 0.55)");
    face.addColorStop(1, "rgba(8, 12, 13, 0.92)");
    g.fillStyle = face;
    g.beginPath();
    g.arc(cx, cy, R, 0, Math.PI * 2);
    g.fill();

    g.lineWidth = 1;
    for (const f of [0.25, 0.5, 0.75, 1]) {
      g.strokeStyle = f === 1 ? "rgba(228, 234, 230, 0.18)" : "rgba(228, 234, 230, 0.06)";
      g.beginPath();
      g.arc(cx, cy, R * f, 0, Math.PI * 2);
      g.stroke();
    }
    g.strokeStyle = "rgba(228, 234, 230, 0.045)";
    g.beginPath();
    g.moveTo(cx - R, cy);
    g.lineTo(cx + R, cy);
    g.moveTo(cx, cy - R);
    g.lineTo(cx, cy + R);
    g.stroke();

    for (let i = 0; i < 72; i++) {
      const a = (i / 72) * Math.PI * 2;
      const long = i % 6 === 0;
      g.strokeStyle = long ? "rgba(228, 234, 230, 0.3)" : "rgba(228, 234, 230, 0.12)";
      g.beginPath();
      g.moveTo(cx + Math.cos(a) * (R + 3), cy + Math.sin(a) * (R + 3));
      g.lineTo(cx + Math.cos(a) * (R + (long ? 9 : 5)), cy + Math.sin(a) * (R + (long ? 9 : 5)));
      g.stroke();
    }

    if (this.sectors.length > 1) {
      g.strokeStyle = "rgba(228, 234, 230, 0.08)";
      for (const s of this.sectors) {
        g.beginPath();
        g.moveTo(cx, cy);
        g.lineTo(cx + Math.cos(s.start) * R, cy + Math.sin(s.start) * R);
        g.stroke();
      }
    }

    const capR = R * Math.sqrt(1 / 1.6);
    g.setLineDash([3, 5]);
    g.strokeStyle = "rgba(244, 169, 64, 0.55)";
    g.beginPath();
    g.arc(cx, cy, capR, 0, Math.PI * 2);
    g.stroke();
    g.setLineDash([]);
    g.font = "600 8px 'Martian Mono', monospace";
    g.fillStyle = "rgba(244, 169, 64, 0.85)";
    g.textAlign = "left";
    g.textBaseline = "middle";
    g.fillText("CAP", cx + Math.cos(-0.62) * capR + 6, cy + Math.sin(-0.62) * capR - 2);

    // Store names ride the bezel, kept upright on the lower half.
    g.font = "600 9px 'Martian Mono', monospace";
    g.fillStyle = "rgba(176, 187, 182, 0.9)";
    g.textAlign = "center";
    for (const s of this.sectors) {
      const a = s.start + s.span / 2;
      g.save();
      g.translate(cx + Math.cos(a) * (R + 18), cy + Math.sin(a) * (R + 18));
      let rot = a + Math.PI / 2;
      if (Math.sin(a) > 0.01) rot += Math.PI;
      g.rotate(rot);
      g.fillText(s.name.toUpperCase(), 0, 0);
      g.restore();
    }
    this.dirty = true;
  }

  frame(t) {
    const dt = Math.min(0.05, (t - this.last) / 1000);
    this.last = t;
    const still = reduceMotion.matches;
    if (!still) {
      this.speed += (this.target - this.speed) * Math.min(1, dt * 2.5);
      this.angle = (this.angle + this.speed * dt) % (Math.PI * 2);
      this.draw(t, false);
    } else if (this.dirty) {
      this.draw(t, true);
    }
    this.dirty = false;
    requestAnimationFrame((tt) => this.frame(tt));
  }

  draw(t, still) {
    const { g, dpr, cx, cy, R } = this;
    if (!this.size) return;
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.clearRect(0, 0, this.c.width, this.c.height);
    if (this.static) g.drawImage(this.static, 0, 0);
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    const A = this.angle;

    if (!still) {
      const trail = 0.95;
      const k = trail / (Math.PI * 2);
      const cone = g.createConicGradient(A - trail, cx, cy);
      cone.addColorStop(0, "rgba(244, 169, 64, 0)");
      cone.addColorStop(k * 0.998, `rgba(244, 169, 64, ${this.sweeping ? 0.34 : 0.19})`);
      cone.addColorStop(k, "rgba(244, 169, 64, 0)");
      cone.addColorStop(1, "rgba(244, 169, 64, 0)");
      g.fillStyle = cone;
      g.beginPath();
      g.arc(cx, cy, R, 0, Math.PI * 2);
      g.fill();
      g.strokeStyle = `rgba(255, 198, 115, ${this.sweeping ? 0.9 : 0.55})`;
      g.lineWidth = 1.2;
      g.beginPath();
      g.moveTo(cx, cy);
      g.lineTo(cx + Math.cos(A) * R, cy + Math.sin(A) * R);
      g.stroke();
    }

    for (const b of this.blips) {
      let glow = 0.6;
      if (!still) {
        let d = (A - b.ang) % (Math.PI * 2);
        if (d < 0) d += Math.PI * 2;
        glow = Math.exp(-d / 1.15);
      }
      const dim = this.focus && !b.p.watch_ids.includes(this.focus);
      const base = b.kind === "deal" ? 0.62 : b.kind === "stock" ? 0.42 : 0.32;
      const alpha = (base + (1 - base) * glow) * (dim ? 0.16 : 1);
      const rad = (b.kind === "deal" ? 2.7 : 2.2) + glow * 1.2;
      if (b.kind === "out") {
        g.strokeStyle = `rgba(133, 146, 141, ${alpha})`;
        g.lineWidth = 1.2;
        g.beginPath();
        g.arc(b.x, b.y, rad - 0.3, 0, Math.PI * 2);
        g.stroke();
      } else {
        if (b.kind === "deal" && !dim) {
          const halo = g.createRadialGradient(b.x, b.y, 0, b.x, b.y, rad * 3.2);
          halo.addColorStop(0, `rgba(244, 169, 64, ${0.1 + 0.24 * glow})`);
          halo.addColorStop(1, "rgba(244, 169, 64, 0)");
          g.fillStyle = halo;
          g.beginPath();
          g.arc(b.x, b.y, rad * 3.2, 0, Math.PI * 2);
          g.fill();
        }
        g.fillStyle = b.kind === "deal" ? `rgba(244, 169, 64, ${alpha})` : `rgba(214, 224, 219, ${alpha})`;
        g.beginPath();
        g.arc(b.x, b.y, rad, 0, Math.PI * 2);
        g.fill();
      }
      if (b.recent && !dim && !still) {
        const ph = (t / 1500 + b.phase) % 1;
        g.strokeStyle = `rgba(244, 169, 64, ${0.6 * (1 - ph)})`;
        g.lineWidth = 1;
        g.beginPath();
        g.arc(b.x, b.y, rad + 2 + ph * 10, 0, Math.PI * 2);
        g.stroke();
      }
      if (this.hover === b) {
        g.strokeStyle = "rgba(255, 198, 115, 0.95)";
        g.lineWidth = 1.4;
        g.beginPath();
        g.arc(b.x, b.y, rad + 5, 0, Math.PI * 2);
        g.stroke();
      }
    }

    g.fillStyle = "rgba(244, 169, 64, 0.9)";
    g.beginPath();
    g.arc(cx, cy, 2, 0, Math.PI * 2);
    g.fill();
  }

  pointer(e) {
    const r = this.c.getBoundingClientRect();
    const x = e.clientX - r.left;
    const y = e.clientY - r.top;
    let best = null;
    let bestD = 13 * 13;
    for (const b of this.blips) {
      const d = (b.x - x) ** 2 + (b.y - y) ** 2;
      if (d < bestD) {
        bestD = d;
        best = b;
      }
    }
    if (best !== this.hover) this.setHover(best);
  }

  setHover(b) {
    this.hover = b;
    this.dirty = true;
    this.c.style.cursor = b ? "pointer" : "default";
    if (!b) {
      this.tip.hidden = true;
      return;
    }
    const p = b.p;
    const vs = p.variants.length;
    let capLine = "no price cap";
    if (p.cap_cents) {
      const pct = Math.round((1 - p.min_price_cents / p.cap_cents) * 100);
      capLine = `cap ${money(p.cap_cents)}  ${pct >= 0 ? `${pct}% under` : `${-pct}% over`}`;
    }
    this.tip.replaceChildren(
      h("b", { text: p.title }),
      h("div", { class: "tip-row", text: `${p.store.toUpperCase()}  ${p.in_stock} of ${vs} in stock` }),
      h("div", { class: `tip-row${p.deals ? " tip-hot" : ""}`, text: `${money(p.min_price_cents)}  ${capLine}` }),
    );
    this.tip.hidden = false;
    this.tip.classList.toggle("below", b.y < 96);
    this.tip.style.left = `${this.c.offsetLeft + b.x}px`;
    this.tip.style.top = `${this.c.offsetTop + b.y}px`;
  }
}

const radar = new Radar($("#scope"), $("#scope-tip"));
radar.onPick = (p) => {
  let el = ui.cards.get(p.id);
  if (!el) {
    clearFilters();
    el = ui.cards.get(p.id);
  }
  if (!el) return;
  el.scrollIntoView({ behavior: reduceMotion.matches ? "auto" : "smooth", block: "center" });
  el.classList.remove("is-flash");
  void el.offsetWidth;
  el.classList.add("is-flash");
};
document.fonts.ready.then(() => radar.paintStatic());

// ---------- rendering ----------
function apply(snap) {
  ui.skew = snap.now - Date.now() / 1000;
  ui.snap = snap;
  syncBusy();
  renderStatus();
  const sig = JSON.stringify({ ...snap, now: 0, sweeping: false });
  if (sig === ui.sig) return;
  ui.sig = sig;
  document.title = snap.totals.deals ? `(${snap.totals.deals}) sweeper` : "sweeper";
  renderStats();
  renderWatches();
  renderStoreSelect();
  renderChips();
  renderGrid();
  renderTape();
  renderStores();
  radar.setData(snap.products, snap.stores);
  radar.setFocus(ui.filters.watch);
  ui.first = false;
}

function syncBusy() {
  const live = ui.busy || Boolean(ui.snap && ui.snap.sweeping);
  document.body.classList.toggle("is-sweeping", live);
  radar.setSweeping(live);
  const btn = $("#sweep-btn");
  btn.disabled = live;
  btn.setAttribute("aria-busy", String(live));
  const slot = btn.querySelector(".slot");
  slot.replaceChildren(icon("refresh", live ? "icon spin" : "icon"));
  btn.querySelector(".btn-label").textContent = live ? "Sweeping" : "Sweep now";
  $("#wf-submit").disabled = live;
}

function renderStatus() {
  const s = ui.snap;
  if (!s) return;
  const live = ui.busy || s.sweeping;

  const last = $("#chip-last");
  if (live) {
    last.className = "chip-s is-live";
    last.replaceChildren(icon("crosshair"), "Sweeping stores");
  } else if (s.last_sweep) {
    last.className = "chip-s";
    last.replaceChildren(`Swept ${ago(s.last_sweep.at)}`);
    last.title = `${clock(s.last_sweep.at)}, took ${(s.last_sweep.duration_ms / 1000).toFixed(1)}s`;
  } else {
    last.className = "chip-s is-off";
    last.replaceChildren("Not swept yet");
  }

  const warn = $("#chip-warn");
  const down = s.last_sweep ? s.last_sweep.stores.filter((r) => !r.ok) : [];
  warn.hidden = live || down.length === 0;
  if (!warn.hidden) {
    warn.replaceChildren(icon("warning"), `${plural(down.length, "store")} unreachable`);
    warn.title = down.map((r) => `${r.name}: ${r.error || "failed"}`).join("\n");
  }

  const next = $("#chip-next");
  next.hidden = !(s.every_minutes && s.next_sweep_at) || live;
  if (!next.hidden) {
    const left = s.next_sweep_at - nowSec();
    const total = s.every_minutes * 60;
    const C = 2 * Math.PI * 5.2;
    let ring = next.querySelector(".ring");
    if (!ring) {
      ring = document.createElementNS(SVG_NS, "svg");
      ring.setAttribute("class", "ring");
      ring.setAttribute("viewBox", "0 0 14 14");
      ring.setAttribute("aria-hidden", "true");
      for (const cls of ["track", "fill"]) {
        const c = document.createElementNS(SVG_NS, "circle");
        c.setAttribute("class", cls);
        c.setAttribute("cx", "7");
        c.setAttribute("cy", "7");
        c.setAttribute("r", "5.2");
        ring.append(c);
      }
      next.replaceChildren(ring, h("span"));
    }
    const fill = ring.querySelector(".fill");
    fill.setAttribute("stroke-dasharray", String(C));
    fill.setAttribute("stroke-dashoffset", String(C * Math.min(1, Math.max(0, left / total))));
    next.querySelector("span").textContent = `Next sweep ${countdown(left)}`;
    next.title = `Auto-sweep every ${s.every_minutes} minutes`;
  }

  const discord = $("#chip-discord");
  discord.className = s.discord ? "chip-s" : "chip-s is-off";
  discord.replaceChildren(icon("discord"), s.discord ? "Discord on" : "Discord off");
  discord.title = s.discord
    ? "Alerts are also posted to your Discord webhook"
    : "Set SWEEP_DISCORD_WEBHOOK before starting the server to post alerts to Discord";
}

function renderStats() {
  const t = ui.snap.totals;
  for (const dd of document.querySelectorAll("#stats dd")) tween(dd, t[dd.dataset.k] || 0);
  const subs = {
    deals: plural(t.deals, "variant"),
    in_stock: plural(t.in_stock, "variant"),
    tracked: plural(t.tracked, "variant"),
    drops: t.drops_7d ? "on the tape" : "none yet",
  };
  for (const el of document.querySelectorAll("#stats .sub")) el.textContent = subs[el.dataset.sub] || "";
}

function tween(el, to) {
  const from = Number(el.dataset.v || 0);
  el.dataset.v = String(to);
  if (from === to || reduceMotion.matches) {
    el.textContent = to.toLocaleString("en-US");
    return;
  }
  const t0 = performance.now();
  const dur = ui.first ? 900 : 600;
  const step = (t) => {
    const k = Math.min(1, (t - t0) / dur);
    const e = 1 - (1 - k) ** 3;
    el.textContent = Math.round(from + (to - from) * e).toLocaleString("en-US");
    if (k < 1) requestAnimationFrame(step);
  };
  requestAnimationFrame(step);
}

function renderWatches() {
  const { watches } = ui.snap;
  if (ui.filters.watch && !watches.some((w) => w.id === ui.filters.watch)) ui.filters.watch = null;
  const list = $("#watch-list");
  list.replaceChildren(...watches.map(watchRow));
  if (!watches.length) list.append(h("li", { class: "watch-empty", text: "No watches yet. Add one below and it starts tracking right away." }));
  $("#watch-hint").hidden = watches.length < 2;
}

function watchRow(w) {
  const active = ui.filters.watch === w.id;
  const main = h(
    "button",
    {
      class: "watch-main",
      type: "button",
      "aria-pressed": String(active),
      title: `${plural(w.products, "product")} (${plural(w.matched, "variant")}) match ${w.title_regex}. Click to filter.`,
    },
    h("span", { class: "tag", text: w.store }),
    h("span", { class: "watch-label" }, w.label, w.is_regex ? h("span", { class: "re", text: "regex" }) : null),
    h(
      "span",
      { class: "watch-counts" },
      h("span", { class: w.deal_products ? "hot" : null }, h("b", { text: w.deal_products }), w.deal_products === 1 ? " deal" : " deals"),
      h("span", {}, h("b", { text: w.stock_products }), " in stock"),
    ),
    h("span", { class: "watch-cap", text: w.max_price_cents != null ? `under ${money(w.max_price_cents)}` : "any price" }),
  );
  main.addEventListener("click", () => {
    ui.filters.watch = active ? null : w.id;
    radar.setFocus(ui.filters.watch);
    renderWatches();
    renderGrid();
  });
  const remove = h("button", { class: "icon-btn", type: "button", "aria-label": `Remove the ${w.label} watch`, title: "Remove watch" }, icon("x"));
  remove.addEventListener("click", () => armRemove(remove, w));
  return h("li", { class: "watch" }, main, remove);
}

function armRemove(btn, w) {
  if (btn.classList.contains("is-armed")) {
    removeWatch(w);
    return;
  }
  btn.classList.add("is-armed");
  btn.replaceChildren("Remove?");
  btn.setAttribute("aria-label", `Confirm removing the ${w.label} watch`);
  setTimeout(() => {
    if (!btn.isConnected) return;
    btn.classList.remove("is-armed");
    btn.replaceChildren(icon("x"));
    btn.setAttribute("aria-label", `Remove the ${w.label} watch`);
  }, 3200);
}

async function removeWatch(w) {
  try {
    const r = await api(`/api/watches/${encodeURIComponent(w.id)}`, { method: "DELETE" });
    if (ui.filters.watch === w.id) ui.filters.watch = null;
    apply(r.snapshot);
    toast(r.notice);
  } catch (e) {
    toast(e.message, "error");
  }
}

function renderStoreSelect() {
  const sel = $("#wf-store");
  const keep = sel.value;
  sel.replaceChildren(...ui.snap.stores.map((s) => h("option", { value: s.name, text: s.name })));
  if (ui.snap.stores.some((s) => s.name === keep)) sel.value = keep;
}

function renderChips() {
  const counts = {};
  for (const p of ui.snap.products) counts[p.store] = (counts[p.store] || 0) + 1;
  const stores = ui.snap.stores.filter((s) => counts[s.name]);
  for (const name of [...ui.filters.stores]) if (!counts[name]) ui.filters.stores.delete(name);
  const wrap = $("#store-chips");
  wrap.hidden = stores.length < 2;
  const all = h("button", { class: "chip", type: "button", "aria-pressed": String(ui.filters.stores.size === 0), text: "All" });
  all.addEventListener("click", () => {
    ui.filters.stores.clear();
    renderChips();
    renderGrid();
  });
  wrap.replaceChildren(
    all,
    ...stores.map((s) => {
      const on = ui.filters.stores.has(s.name);
      const b = h("button", { class: "chip", type: "button", "aria-pressed": String(on) }, s.name, h("span", { class: "n", text: counts[s.name] }));
      b.addEventListener("click", () => {
        if (on) ui.filters.stores.delete(s.name);
        else ui.filters.stores.add(s.name);
        renderChips();
        renderGrid();
      });
      return b;
    }),
  );
}

const recentDrop = (v) =>
  v.prev_price_cents != null && v.prev_price_cents > v.price_cents && v.price_changed_at != null && nowSec() - v.price_changed_at < RECENT_SECS;

function visibleProducts() {
  const f = ui.filters;
  const q = f.q.trim().toLowerCase();
  const list = ui.snap.products.filter(
    (p) =>
      (!q || p.title.toLowerCase().includes(q) || p.store.toLowerCase().includes(q)) &&
      (f.stores.size === 0 || f.stores.has(p.store)) &&
      (!f.deals || p.deals > 0) &&
      (!f.instock || p.in_stock > 0) &&
      (!f.watch || p.watch_ids.includes(f.watch)),
  );
  if (f.sort === "price") list.sort((a, b) => a.min_price_cents - b.min_price_cents);
  else if (f.sort === "recent") list.sort((a, b) => (b.last_change_at || 0) - (a.last_change_at || 0));
  else if (f.sort === "name") list.sort((a, b) => a.title.localeCompare(b.title));
  return list;
}

function renderGrid() {
  const s = ui.snap;
  const grid = $("#grid");
  const list = visibleProducts();
  ui.cards.clear();
  $("#count").textContent = s.products.length
    ? list.length === s.products.length
      ? plural(s.products.length, "product")
      : `${list.length} of ${plural(s.products.length, "product")}`
    : "";

  if (!s.watches.length) {
    grid.replaceChildren();
    return showEmpty("crosshair", "Nothing to watch yet.", ["Add a watch up top: pick a store, type a keyword, set a max price."]);
  }
  if (!s.seeded) {
    grid.replaceChildren();
    return showEmpty("crosshair", "No readings yet.", [
      "Hit ",
      h("b", { text: "Sweep now" }),
      " (or press ",
      h("kbd", { text: "S" }),
      ") to take the first reading. It saves quietly, so nothing pings until something changes.",
    ]);
  }
  if (!s.products.length) {
    grid.replaceChildren();
    return showEmpty("search", "No matches in these stores.", ["None of your watches match a product title right now. A broader keyword usually helps."]);
  }
  if (!list.length) {
    grid.replaceChildren();
    const clear = h("button", { class: "btn btn-ghost", type: "button", text: "Clear filters" });
    clear.addEventListener("click", clearFilters);
    return showEmpty("search", "Nothing matches these filters.", ["Loosen a filter or clear them all."], clear);
  }

  $("#empty").hidden = true;
  const frag = document.createDocumentFragment();
  list.forEach((p, i) => {
    const el = card(p);
    if (ui.first && i < 18) {
      el.classList.add("reveal");
      el.style.setProperty("--i", String(i));
    }
    ui.cards.set(p.id, el);
    frag.append(el);
  });
  grid.replaceChildren(frag);
}

function showEmpty(iconName, title, body, action) {
  const box = $("#empty");
  box.replaceChildren(icon(iconName), h("h3", { text: title }), h("p", {}, ...body), action || null);
  box.hidden = false;
}

// "Dark Tan / S", "Dark Tan / M" become "S", "M" when every variant shares the leading part.
function shortLabels(titles) {
  let parts = titles.map((t) => t.split(" / "));
  while (parts.every((x) => x.length > 1) && parts.every((x) => x[0] === parts[0][0])) parts = parts.map((x) => x.slice(1));
  return parts.map((x) => x.join(" / "));
}

function card(p) {
  const out = p.in_stock === 0;
  const unlisted = p.variants.every((v) => !v.listed);
  const drops = p.variants.filter((v) => v.available && recentDrop(v));
  const bestDrop = drops.reduce((m, v) => Math.max(m, v.prev_price_cents - v.price_cents), 0);

  let flag = null;
  if (unlisted) flag = h("span", { class: "flag flag-out", text: "Unlisted" });
  else if (out) flag = h("span", { class: "flag flag-out", text: "Sold out" });
  else if (bestDrop > 0) flag = h("span", { class: "flag flag-drop" }, icon("drop", "icon-xs"), `${money(bestDrop)} off`);
  else if (p.deals) flag = h("span", { class: "flag flag-deal", text: "Deal" });

  const live = p.variants.filter((v) => v.available);
  const spread = new Set((live.length ? live : p.variants).map((v) => v.price_cents)).size > 1;
  const cheapest = (live.length ? live : p.variants).find((v) => v.price_cents === p.min_price_cents);
  const was = cheapest && recentDrop(cheapest) ? h("s", { class: "was", text: money(cheapest.prev_price_cents) }) : null;

  const img = p.image ? sizedImage(p.image, 480) : null;
  const media = extLink(p.url, "media", img ? h("img", { src: img, alt: "", loading: "lazy", decoding: "async" }) : h("span", { class: "ph" }, icon("box")));
  media.setAttribute("tabindex", "-1");
  media.setAttribute("aria-hidden", "true");
  const im = media.querySelector("img");
  if (im) im.addEventListener("error", () => im.replaceWith(h("span", { class: "ph" }, icon("box"))), { once: true });

  const showVariants = p.variants.length > 1 || !/^default( title)?$/i.test(p.variants[0].title);
  const labels = shortLabels(p.variants.map((v) => v.title));
  const MAX = 9;
  const chips = showVariants
    ? [
        ...p.variants.slice(0, MAX).map((v, i) =>
          h("span", {
            class: `v ${!v.available ? "v-out" : v.under_cap ? "v-deal" : ""}`,
            title: `${v.title}: ${money(v.price_cents)}, ${v.available ? (v.under_cap ? "in stock, under cap" : "in stock, over cap") : v.listed ? "sold out" : "no longer listed"}`,
            text: labels[i],
          }),
        ),
        p.variants.length > MAX ? h("span", { class: "v v-more", text: `+${p.variants.length - MAX}` }) : null,
      ]
    : [];

  const changed = p.last_change_at ? h("span", { class: drops.length ? "hot" : null, text: `changed ${ago(p.last_change_at)}` }) : h("span", { text: "steady" });

  return h(
    "article",
    { class: `card${p.deals ? " is-deal" : ""}${out ? " is-out" : ""}` },
    media,
    h(
      "div",
      { class: "body" },
      h("div", { class: "row" }, h("span", { class: "store", text: p.store }), flag),
      h("h3", { class: "title" }, extLink(p.url, null, p.title)),
      h(
        "div",
        { class: "price-row" },
        h("span", { class: "price" }, spread ? h("small", { text: "from" }) : null, money(p.min_price_cents)),
        was,
        h("span", { class: "cap", text: p.cap_cents != null ? `cap ${money(p.cap_cents)}` : "no cap" }),
      ),
      chips.length ? h("div", { class: "variants" }, ...chips) : null,
      h("div", { class: "foot" }, h("span", { text: `${p.in_stock}/${p.variants.length} in stock` }), changed),
    ),
  );
}

function renderTape() {
  const { alerts } = ui.snap;
  const list = $("#tape");
  $("#tape-count").textContent = alerts.length ? `last ${alerts.length}` : "";
  if (!alerts.length) {
    list.replaceChildren(h("li", { class: "tape-empty", text: "Quiet so far. New arrivals, restocks and price drops print here as they happen." }));
    return;
  }
  list.replaceChildren(
    ...alerts.map((a) => {
      const key = `${a.at}:${a.store}:${a.variant_id}:${a.event.kind}`;
      const fresh = !ui.first && !ui.seenAlerts.has(key);
      ui.seenAlerts.add(key);
      return ticket(a, fresh);
    }),
  );
}

function ticket(a, fresh) {
  const kind = a.event.kind;
  const label = { new: "New", restock: "Restock", price_drop: "Price drop" }[kind] || kind;
  const variant = /^default( title)?$/i.test(a.variant_title) ? "" : `${a.variant_title} / `;
  const price =
    kind === "price_drop"
      ? h(
          "div",
          { class: "t-price" },
          h("s", { text: moneyFull(a.event.from) }),
          h("span", { class: "t-arrow", text: "→" }),
          h("b", { text: moneyFull(a.event.to) }),
          h("span", { class: "t-save", text: `save ${moneyFull(a.event.from - a.event.to)}` }),
        )
      : h("div", { class: "t-price" }, h("b", { text: moneyFull(a.price_cents) }));
  return h(
    "li",
    { class: `ticket${fresh ? " is-fresh" : ""}` },
    h(
      "div",
      { class: "t-top" },
      h("time", { class: "t-time", datetime: new Date(a.at * 1000).toISOString(), text: clock(a.at) }),
      h("span", { class: `stamp stamp-${kind}`, text: label }),
    ),
    extLink(a.url, "t-title", a.product_title),
    h("div", { class: "t-sub", text: `${variant}${a.store}` }),
    price,
  );
}

function renderStores() {
  $("#store-list").replaceChildren(
    ...ui.snap.stores.map((st) => {
      const r = st.last;
      const state = !r ? "" : r.ok ? "ok" : "bad";
      let host = st.base_url;
      try {
        host = new URL(st.base_url).host.replace(/^www\./, "");
      } catch {
        // keep the raw URL
      }
      const meta = !r ? `${host}  not swept yet` : r.ok ? `${host}  ${plural(r.products, "product")}` : `${host}  unreachable`;
      return h(
        "li",
        { class: "store-row", title: r && r.error ? r.error : null },
        h("i", { class: `dot ${state}`, "aria-hidden": "true" }),
        h("div", { class: "store-info" }, extLink(st.base_url, "store-name", st.name), h("div", { class: `store-meta ${state === "bad" ? "bad" : ""}`, text: meta })),
        h("span", { class: "store-watch", text: plural(st.watches, "watch", "watches") }),
      );
    }),
  );
}

// ---------- actions ----------
function toast(message, kind = "info") {
  const t = h(
    "div",
    { class: `toast${kind === "error" ? " is-error" : ""}`, role: kind === "error" ? "alert" : "status" },
    icon(kind === "error" ? "warning" : "crosshair"),
    h("span", { text: message }),
  );
  $("#toasts").append(t);
  setTimeout(() => {
    t.classList.add("is-leaving");
    setTimeout(() => t.remove(), 260);
  }, kind === "error" ? 7500 : 5200);
}

async function sweep() {
  if (ui.busy || (ui.snap && ui.snap.sweeping)) return;
  ui.busy = true;
  syncBusy();
  renderStatus();
  try {
    const r = await api("/api/sweep", { method: "POST" });
    ui.busy = false;
    apply(r.snapshot);
    toast(r.notice, /Couldn't reach|didn't take/.test(r.notice) ? "error" : "info");
  } catch (e) {
    toast(e.message, "error");
  } finally {
    ui.busy = false;
    syncBusy();
    renderStatus();
  }
}

function clearFilters() {
  ui.filters = { q: "", stores: new Set(), deals: false, instock: false, watch: null, sort: ui.filters.sort };
  $("#q").value = "";
  for (const t of document.querySelectorAll(".toggle")) t.setAttribute("aria-pressed", "false");
  radar.setFocus(null);
  renderWatches();
  renderChips();
  renderGrid();
}

function setOffline(on) {
  ui.offline = on;
  $("#offline").hidden = !on;
}

async function poll() {
  clearTimeout(ui.pollTimer);
  try {
    apply(await api("/api/snapshot"));
    setOffline(false);
  } catch {
    setOffline(true);
  }
  const wait = ui.offline ? 4000 : ui.snap && ui.snap.sweeping ? 1200 : 10000;
  ui.pollTimer = setTimeout(poll, wait);
}

// ---------- wiring ----------
for (const slot of document.querySelectorAll(".slot[data-icon]")) slot.replaceChildren(icon(slot.dataset.icon));

$("#sweep-btn").addEventListener("click", sweep);

const form = $("#watch-form");
const formError = $("#wf-error");
form.addEventListener("submit", async (e) => {
  e.preventDefault();
  formError.hidden = true;
  const els = form.elements;
  const body = {
    store: els.namedItem("store").value,
    query: els.namedItem("query").value,
    regex: els.namedItem("regex").checked,
    max_price: els.namedItem("max_price").value,
  };
  if (!body.query.trim()) {
    formError.textContent = "Type a keyword to watch for.";
    formError.hidden = false;
    els.namedItem("query").focus();
    return;
  }
  const submit = $("#wf-submit");
  ui.busy = true;
  syncBusy();
  submit.querySelector(".slot").replaceChildren(icon("refresh", "icon spin"));
  submit.querySelector(".btn-label").textContent = "Adding";
  try {
    const r = await api("/api/watches", { method: "POST", body });
    els.namedItem("query").value = "";
    els.namedItem("max_price").value = "";
    els.namedItem("regex").checked = false;
    ui.busy = false;
    apply(r.snapshot);
    toast(r.notice, /didn't answer/.test(r.notice) ? "error" : "info");
  } catch (err) {
    formError.textContent = err.message;
    formError.hidden = false;
  } finally {
    ui.busy = false;
    syncBusy();
    submit.querySelector(".slot").replaceChildren(icon("plus"));
    submit.querySelector(".btn-label").textContent = "Add watch";
  }
});

let searchTimer = 0;
$("#q").addEventListener("input", (e) => {
  clearTimeout(searchTimer);
  searchTimer = setTimeout(() => {
    ui.filters.q = e.target.value;
    if (ui.snap) renderGrid();
  }, 90);
});

for (const t of document.querySelectorAll(".toggle")) {
  t.addEventListener("click", () => {
    const key = t.dataset.filter;
    ui.filters[key] = !ui.filters[key];
    t.setAttribute("aria-pressed", String(ui.filters[key]));
    if (ui.snap) renderGrid();
  });
}

$("#sort").addEventListener("change", (e) => {
  ui.filters.sort = e.target.value;
  if (ui.snap) renderGrid();
});

document.addEventListener("keydown", (e) => {
  if (e.metaKey || e.ctrlKey || e.altKey) return;
  const tag = (e.target.tagName || "").toLowerCase();
  const typing = tag === "input" || tag === "select" || tag === "textarea" || e.target.isContentEditable;
  if (e.key === "Escape" && e.target.id === "q") {
    e.target.value = "";
    ui.filters.q = "";
    if (ui.snap) renderGrid();
    e.target.blur();
    return;
  }
  if (typing) return;
  if (e.key === "/") {
    e.preventDefault();
    $("#q").focus();
  } else if (e.key === "s" || e.key === "S") {
    e.preventDefault();
    sweep();
  }
});

document.addEventListener("visibilitychange", () => {
  if (!document.hidden) poll();
});
setInterval(renderStatus, 1000);
poll();
