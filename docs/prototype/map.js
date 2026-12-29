// Rivers too small for the Natural Earth data, traced by hand.
const EXTRA_RIVERS = [
  [[36.0,32.25],[35.8,32.2],[35.56,32.11]] // Jabbok
];
const HILLS = [ // lon, lat, spread east-west, spread north-south, count
  [44.3,39.6,2.2,.9,45],[36.5,38,4,1,60],[32,37.3,3,.8,35],[47,34,1.5,2.5,45],[44,36.8,2,.9,25],
  [35.2,31.8,.25,1.1,40],[35.85,32.1,.3,1.2,30],[36,33.9,.3,.7,20],[34,28.7,.7,.6,22],[35.6,30.3,.3,.8,18],[38,27,2,2,20]
];
const LABELS = [ // text, lon, lat, smallest and largest view width in degrees
  ["THE GREAT SEA",30.5,33.6,6,60],["EGYPT",29.8,27.8,5,60],["CANAAN",34.85,30.95,2.5,14],["MESOPOTAMIA",42.3,34.9,9,60],
  ["ARABIA",41,28,8,60],["ASSYRIA",43,36.4,7,30],["Red Sea",35.5,25.5,7,60],["Euphrates",40.6,35.2,4,25],["Nile",30.5,28.7,3,20],
  ["GALILEE",35.38,32.85,1,7,"nt"],["SAMARIA",35.15,32.3,1.5,7,"nt"],["JUDEA",35.0,31.55,1.5,8,"nt"],
  ["SYRIA",37.5,35,7,30,"nt"],["ASIA MINOR",31,39,9,60,"nt"],["MACEDONIA",22.3,41.2,6,30,"nt"],["GREECE",21.8,39.3,6,30,"nt"],["ITALY",14,41.7,6,60,"nt"],
  ["MIDIAN",35.8,28.0,4,22],["EDOM",35.75,30.25,3,14],["MOAB",36.05,31.1,2.5,12],["Salt Sea",35.88,31.33,1,9],["Jordan",35.68,32.45,1,6]
];

const { land, rivers } = window.GEO;
// The Dead Sea has shrunk, so the modern outline is swapped for an approximation of
// its older one: a single lake, with the Lisan peninsula reaching in from the east.
const DEAD_SEA = [[35.47,31.76],[35.52,31.775],[35.56,31.76],[35.585,31.70],[35.59,31.60],[35.575,31.50],[35.578,31.42],[35.56,31.36],
  [35.525,31.345],[35.485,31.33],[35.465,31.29],[35.475,31.25],[35.50,31.232],[35.522,31.215],[35.52,31.15],[35.505,31.06],[35.475,30.985],
  [35.43,30.965],[35.39,31.02],[35.40,31.12],[35.39,31.24],[35.41,31.33],[35.39,31.41],[35.395,31.47],[35.42,31.55],[35.45,31.65],[35.46,31.72]];
const inDeadSeaArea = ring => ring.every(([x, y]) => x > 35.2 && x < 35.8 && y > 30.7 && y < 31.95);
const lakes = [...window.GEO.lakes.filter(ring => !inDeadSeaArea(ring)), DEAD_SEA];
const bounds = pts => [Math.min(...pts.map(p => p[0])), Math.min(...pts.map(p => p[1])), Math.max(...pts.map(p => p[0])), Math.max(...pts.map(p => p[1]))];
const allRivers = [...rivers, ...EXTRA_RIVERS].map(pts => ({ pts, box: bounds(pts) }));

let seed = 7;
const rand = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
const hills = [];
for (const [x, y, w, h, n] of HILLS)
  for (let i = 0; i < n; i++) hills.push([x + (rand() - .5) * 2 * w, y + (rand() - .5) * 2 * h, .6 + rand() * .7]);
const sands = [];
for (const [x, y, w, h, n] of window.DESERTS)
  for (let i = 0; i < n; i++) sands.push([x + (rand() + rand() - 1) * w, y + (rand() + rand() - 1) * h, rand()]);

const canvas = document.getElementById("map"), g = canvas.getContext("2d");
let W, H, U, grain;
function resize() {
  const dpr = window.devicePixelRatio || 1;
  W = innerWidth; H = innerHeight; U = Math.max(.6, Math.min(W / 1280, H / 720));
  canvas.width = W * dpr; canvas.height = H * dpr;
  g.setTransform(dpr, 0, 0, dpr, 0, 0);
  const t = document.createElement("canvas"); t.width = t.height = 256;
  const c = t.getContext("2d");
  for (let i = 0; i < 2600; i++) {
    c.fillStyle = rand() < .5 ? "rgba(90,60,25,.07)" : "rgba(255,245,210,.09)";
    c.beginPath(); c.arc(rand() * 256, rand() * 256, .5 + rand() * 1.8, 0, 7); c.fill();
  }
  grain = g.createPattern(t, "repeat");
}
addEventListener("resize", resize); resize();

const FONT = '"Palatino Linotype", Palatino, Georgia, serif';
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const ease = t => t < .5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
const routeOf = e => e.route ? e.route.map(p => typeof p === "string" ? P[p] : p) : null;
const bookOf = e => e.ref.slice(0, e.ref.lastIndexOf(" "));
// The events already shown from the current book. Their places stay on the map.
const earlier = () => EVENTS.slice(0, index).filter(v => bookOf(v) === bookOf(EVENTS[index]));
const placeKey = e => e.mark || e.at || e.route[e.route.length - 1];

// The view that frames an event: centre, and width in degrees of longitude.
function viewFor(e) {
  const pts = e.route ? routeOf(e) : [P[e.at]];
  const xs = pts.map(p => p[0]), ys = pts.map(p => p[1]);
  const x = (Math.min(...xs) + Math.max(...xs)) / 2, y = (Math.min(...ys) + Math.max(...ys)) / 2;
  const tall = (Math.max(...ys) - Math.min(...ys)) * (W / H) / Math.cos(y * Math.PI / 180);
  const wide = Math.max(Math.max(...xs) - Math.min(...xs), tall) * 1.7;
  const least = P[placeKey(e)][3] === 2 ? 7 : 4.5;
  const w = e.span || clamp(wide, least, 48);
  return { x, y: y - w * H / W * .07, w };  // leave room for the caption
}

// Pace 1 is the most leisurely and 5 the briskest.
const PACES = [
  { name: "Very leisurely", factor: 1.9 }, { name: "Leisurely", factor: 1.4 }, { name: "Normal", factor: 1 },
  { name: "Brisk", factor: .75 }, { name: "Very brisk", factor: .55 }
];
let pace = 3;
try { pace = +localStorage.getItem("biblemap-pace") || 3; } catch {}
pace = Math.max(1, Math.min(5, Math.round(pace)));

// How long an event takes: the glide, then any journey being drawn, and only then
// the time to read and look around, longer when there is more to read.
function timing(e, moving) {
  const travel = 4500 * moving;
  const draw = (e.route ? 5000 : 1000) * moving;
  const words = `${e.title} ${e.text} ${window.VERSES[e.ref] || ""}`.trim().split(/\s+/).length;
  const read = (9000 + 350 * words) * PACES[pace - 1].factor;
  return { travel, draw, read, total: travel + draw + read };
}
// Movement changes less with pace than reading time does.
const movingFor = () => Math.sqrt(PACES[pace - 1].factor);
let index = 0, started = performance.now(), from, paused = false, pausedAt = 0, moving = movingFor();
function stored(name) { try { return localStorage.getItem(name); } catch { return null; } }
// Where to begin: "resume" where it left off, a "random" book, or a named book.
let testament = stored("biblemap-testament") || "both";
const shown = v => testament === "both" || (testament === "nt") === !!v.nt;
const booksShown = () => [...new Set(EVENTS.filter(shown).map(v => v.ref.slice(0, v.ref.lastIndexOf(" "))))];
// The nearest event at or after i (or before it, stepping back) that is being shown.
function allowed(i, step = 1) {
  const n = EVENTS.length;
  i = ((i % n) + n) % n;
  while (!shown(EVENTS[i])) i = (i + step + n) % n;
  return i;
}
const firstOf = book => EVENTS.findIndex(v => v.ref.slice(0, v.ref.lastIndexOf(" ")) === book);
let startWith = stored("biblemap-start") || "resume";
function startingIndex() {
  const books = booksShown();
  if (startWith === "random") return firstOf(books[Math.floor(Math.random() * books.length)]);
  if (books.includes(startWith)) return firstOf(startWith);
  return allowed(+stored("biblemap-index") || 0);
}
function save() { try { localStorage.setItem("biblemap-index", index); } catch {} }
index = location.hash ? clamp((+location.hash.slice(1) || 1) - 1, 0, EVENTS.length - 1) : startingIndex();
from = { x: 38, y: 33, w: 30 };
let view = { ...from };

function go(i, step = 1) {
  from = { ...view };
  index = allowed(i, step);
  started = performance.now(); if (paused) pausedAt = started;
  moving = movingFor();
  save();
}
addEventListener("keydown", e => {
  if (e.key === "ArrowRight") go(index + 1);
  else if (e.key === "ArrowLeft") go(index - 1, -1);
  else if (e.key === "Home") go(0);
  else if (e.key === "PageDown" || e.key === "PageUp") {
    // Jump to the first event of the next or previous book.
    const firsts = EVENTS.map((v, i) => i).filter(i => shown(EVENTS[i]) && (!i || bookOf(EVENTS[i]) !== bookOf(EVENTS[i - 1])));
    const here = firsts.filter(i => i <= index).length - 1;
    go(firsts[(here + (e.key === "PageDown" ? 1 : firsts.length - 1)) % firsts.length]);
  }
  else if (e.key === " ") {
    paused = !paused;
    if (paused) pausedAt = performance.now(); else started += performance.now() - pausedAt;
  }
  else if (e.key === "+" || e.key === "=") setPace(pace + 1);
  else if (e.key === "-") setPace(pace - 1);
  else if (e.key === "s" || e.key === "S") showSettings(panel.hidden);
  else if (e.key === "Escape") showSettings(false);
});

const panel = document.getElementById("settings"), gear = document.getElementById("gear");
const slider = document.getElementById("pace");
function describePace() {
  slider.value = pace;
  document.getElementById("paceName").textContent = PACES[pace - 1].name;
  const all = EVENTS.filter(shown).map(v => timing(v, movingFor()));
  const average = all.reduce((sum, t) => sum + t.read, 0) / all.length;
  const minutes = all.reduce((sum, t) => sum + t.total, 0) / 60000;
  document.getElementById("paceNote").textContent =
    `About ${Math.round(average / 1000)} seconds to read after each animation. All ${all.length} events take about ${Math.round(minutes)} minutes.`;
}
function setPace(value) {
  pace = clamp(Math.round(value), 1, 5);
  try { localStorage.setItem("biblemap-pace", pace); } catch {}
  describePace();
}
function showSettings(show) {
  panel.hidden = !show;
  document.body.classList.toggle("pointing", show);
  if (show) slider.focus();
}
slider.addEventListener("input", () => setPace(+slider.value));
gear.addEventListener("click", () => showSettings(panel.hidden));
document.getElementById("done").addEventListener("click", () => showSettings(false));
// Keys pressed in the panel belong to the panel, apart from those that close it.
panel.addEventListener("keydown", e => { if (!["Escape", "s", "S"].includes(e.key)) e.stopPropagation(); });
panel.addEventListener("dblclick", e => e.stopPropagation());
// The pointer and the settings button show only while the mouse is in use.
let idle;
addEventListener("mousemove", () => {
  document.body.classList.add("moved");
  clearTimeout(idle);
  idle = setTimeout(() => document.body.classList.remove("moved"), 3000);
});
describePace();

const startSelect = document.getElementById("start");
function listBooks() {
  startSelect.length = 2;  // keep "where I left off" and "a random book"
  for (const book of booksShown()) startSelect.add(new Option(book, book));
  if (![...startSelect.options].some(o => o.value === startWith)) startWith = "resume";
  startSelect.value = startWith;
}
listBooks();
const testamentSelect = document.getElementById("testament");
testamentSelect.value = testament;
testamentSelect.addEventListener("change", () => {
  testament = testamentSelect.value;
  try { localStorage.setItem("biblemap-testament", testament); } catch {}
  listBooks();
  describePace();
  if (!shown(EVENTS[index])) go(index);
});
startSelect.addEventListener("change", () => {
  startWith = startSelect.value;
  try { localStorage.setItem("biblemap-start", startWith); } catch {}
  if (booksShown().includes(startWith)) go(firstOf(startWith));  // and go there now
});

addEventListener("dblclick", () => document.fullscreenElement ? document.exitFullscreen() : document.documentElement.requestFullscreen());

let K = 1, S = 1;
const X = lon => (lon - view.x) * S * K + W / 2;
const Y = lat => (view.y - lat) * S + H / 2;
function trace(pts, closed) {
  g.beginPath();
  pts.forEach((p, i) => i ? g.lineTo(X(p[0]), Y(p[1])) : g.moveTo(X(p[0]), Y(p[1])));
  if (closed) g.closePath();
}

function addRings(rings) {
  for (const r of rings) {
    r.forEach((p, i) => i ? g.lineTo(X(p[0]), Y(p[1])) : g.moveTo(X(p[0]), Y(p[1])));
    g.closePath();
  }
}
const offScreen = (x, y) => x < -30 || x > W + 30 || y < -30 || y > H + 30;

function drawLand() {
  g.lineJoin = g.lineCap = "round";
  g.fillStyle = "#9db4a3"; g.fillRect(0, 0, W, H);
  g.beginPath(); addRings(land);
  g.strokeStyle = "rgba(70,105,100,.22)"; g.lineWidth = 12 * U; g.stroke();
  g.fillStyle = "#d9c393"; g.fill("evenodd");
  g.fillStyle = grain; g.fill("evenodd");
  g.strokeStyle = "#5c4526"; g.lineWidth = 1.3 * U; g.stroke();

  g.save(); g.clip("evenodd");
  const dune = clamp(S * .02, 2, 7) * U;
  g.strokeStyle = "rgba(150,105,50,.45)"; g.fillStyle = "rgba(130,90,45,.4)"; g.lineWidth = U;
  for (const [lon, lat, kind] of sands) {
    const x = X(lon), y = Y(lat);
    if (offScreen(x, y)) continue;
    if (kind < .25) { g.beginPath(); g.moveTo(x - dune * 1.5, y); g.quadraticCurveTo(x, y - dune, x + dune * 1.5, y); g.quadraticCurveTo(x + dune * 2.2, y + dune * .5, x + dune * 3, y); g.stroke(); }
    else g.fillRect(x, y, 1.6 * U, 1.6 * U);
  }
  const size = clamp(S * .05, 4, 13) * U;
  g.strokeStyle = "rgba(105,75,38,.55)"; g.lineWidth = 1.2 * U;
  for (const [lon, lat, s] of hills) {
    const x = X(lon), y = Y(lat), r = size * s;
    if (offScreen(x, y)) continue;
    g.beginPath(); g.moveTo(x - r, y); g.quadraticCurveTo(x, y - r * 1.6, x + r, y); g.stroke();
  }
  g.restore();

  g.strokeStyle = "#5f8480";
  g.lineWidth = clamp(S * .012, 1.2, 4) * U;
  const west = view.x - view.w / 2 - 1, east = view.x + view.w / 2 + 1;
  for (const { pts, box } of allRivers) if (box[2] > west && box[0] < east) { trace(pts, false); g.stroke(); }
  g.beginPath(); addRings(lakes);
  g.fillStyle = "#8aa99d"; g.fill("evenodd");
  g.strokeStyle = "#5c4526"; g.lineWidth = 1.1 * U; g.stroke();

  g.strokeStyle = "rgba(115,80,40,.5)"; g.lineWidth = 1.6 * U; g.setLineDash([2 * U, 6 * U]);
  for (const [, pts] of window.ROADS) { trace(pts, false); g.stroke(); }
  g.setLineDash([]);
  g.textAlign = "center"; g.textBaseline = "middle";
  // Older names belong to the Old Testament, later ones to the New.
  const nt = !!EVENTS[index].nt, oldNames = ["CANAAN", "MESOPOTAMIA", "ASSYRIA", "MIDIAN", "EDOM", "MOAB"];
  for (const [text, lon, lat, min, max, only] of LABELS) {
    if ((only === "nt" && !nt) || (nt && oldNames.includes(text))) continue;
    const a = clamp(Math.min(view.w - min, max - view.w) / 1.5, 0, 1);
    if (!a) continue;
    const caps = text === text.toUpperCase();
    g.font = `${caps ? "" : "italic "}${(caps ? 22 : 16) * U}px ${FONT}`;
    g.letterSpacing = caps ? `${5 * U}px` : "0px";
    g.fillStyle = `rgba(92,66,32,${.6 * a})`;
    g.fillText(text, X(lon), Y(lat));
  }
  g.letterSpacing = "0px";
}

function halo(text, x, y, color) {
  g.lineWidth = 4 * U; g.strokeStyle = "rgba(226,208,162,.9)"; g.strokeText(text, x, y);
  g.fillStyle = color; g.fillText(text, x, y);
}

// Screen boxes already spoken for, so that names never pile up.
let taken = [];
function claim(x1, y1, x2, y2, force) {
  if (!force && taken.some(t => x1 < t[2] && x2 > t[0] && y1 < t[3] && y2 > t[1])) return false;
  taken.push([x1, y1, x2, y2]);
  return true;
}

function glyph(kind, x, y, r) {
  g.strokeStyle = "#5c4022"; g.fillStyle = "#c4a46c"; g.lineWidth = 1.4 * U;
  const shape = (pts, fill = true) => {
    g.beginPath(); pts.forEach(([a, b], i) => i ? g.lineTo(x + a * r, y + b * r) : g.moveTo(x + a * r, y + b * r));
    if (fill) { g.closePath(); g.fill(); }
    g.stroke();
  };
  const disc = (a, b, c, color) => { g.fillStyle = color; g.beginPath(); g.arc(x + a * r, y + b * r, c * r, 0, 7); g.fill(); g.stroke(); };
  if (kind === "peak") {
    shape([[-1.3,.6],[0,-1.1],[1.3,.6]]);
    g.fillStyle = "#6e5030"; g.beginPath(); g.moveTo(x, y - 1.1 * r); g.lineTo(x + 1.3 * r, y + .6 * r); g.lineTo(x + .2 * r, y + .6 * r); g.fill();
  } else if (kind === "pyramids") {
    for (const [dx, k] of [[-1.3,.7],[1.2,.55],[0,1]]) {
      shape([[dx - k, .6],[dx, .6 - 1.6 * k],[dx + k, .6]]);
      shape([[dx, .6 - 1.6 * k],[dx + .25 * k, .6]], false);
    }
  } else if (kind === "ziggurat") {
    shape([[-1.2,.6],[-1.2,.1],[-.8,.1],[-.8,-.4],[-.4,-.4],[-.4,-.9],[.4,-.9],[.4,-.4],[.8,-.4],[.8,.1],[1.2,.1],[1.2,.6]]);
  } else if (kind === "city") {
    shape([[-1,.6],[-1,-.7],[-.65,-.7],[-.65,-.35],[-.3,-.35],[-.3,-1],[.3,-1],[.3,-.35],[.65,-.35],[.65,-.7],[1,-.7],[1,.6]]);
  } else if (kind === "palms") {
    for (const [dx, h] of [[-.6,1],[.6,.75]]) {
      shape([[dx, .7],[dx + .15, -h + .3]], false);
      for (const [a, b] of [[-.7,.15],[-.45,-.4],[.45,-.4],[.7,.15]]) {
        g.strokeStyle = "#4f6b39"; g.beginPath(); g.moveTo(x + (dx + .15) * r, y + (-h + .3) * r);
        g.quadraticCurveTo(x + (dx + a / 2) * r, y + (-h + b - .1) * r, x + (dx + a) * r, y + (-h + .3 + b) * r); g.stroke();
      }
      g.strokeStyle = "#5c4022";
    }
    shape([[-1.2,.8],[1.2,.8]], false);
  } else if (kind === "cedar") {
    shape([[0,.3],[0,.8]], false);
    g.fillStyle = "#6f8450"; shape([[0,-1.2],[.55,-.4],[.25,-.4],[.9,.3],[-.9,.3],[-.25,-.4],[-.55,-.4]]);
  } else if (kind === "oak") {
    shape([[0,0],[0,.8]], false);
    for (const [a, b] of [[-.5,-.2],[.5,-.2],[0,-.7]]) disc(a, b, .55, "#7d8f55");
  } else if (kind === "well") {
    disc(0, .1, .6, "#c4a46c"); disc(0, .1, .25, "#5f8480");
  }
}

function drawLandmarks(e) {
  const size = clamp(S * .06, 7, 12) * U;
  const shown = window.LANDMARKS.filter(m => view.w < m[4] * 1.4 && !(e.nt && ["Nineveh", "Ashur", "Mari", "Ebla", "Ugarit", "Ziggurat", "Oaks of Mamre"].includes(m[3]))).map(([kind, lon, lat, name, max]) => ({ kind, x: X(lon), y: Y(lat), name, max }))
    .filter(m => !offScreen(m.x, m.y));
  // A landmark standing where the event is moves aside, clear of the marker.
  const [px, py] = [X(P[placeKey(e)][0]), Y(P[placeKey(e)][1])];
  for (const m of shown) if (Math.hypot(m.x - px, m.y - py) < 28 * U) { m.x = px - 34 * U; m.y = py + 4 * U; }
  for (const m of shown) { glyph(m.kind, m.x, m.y, size); claim(m.x - size, m.y - size, m.x + size, m.y + size, true); }
  g.font = `italic ${13 * U}px ${FONT}`; g.textBaseline = "middle";
  const named = new Set([...earlier(), e].map(v => P[placeKey(v)][2]));
  if (e.route && typeof e.route[0] === "string") named.add(P[e.route[0]][2]);
  for (const m of shown) {
    if (view.w > m.max || named.has(m.name.replace(" (trad.)", ""))) continue;
    const w = g.measureText(m.name).width, gap = size * 1.6;
    const spots = [["left", m.x + gap, m.y, m.x + gap], ["right", m.x - gap, m.y, m.x - gap - w], ["center", m.x, m.y + size + 9 * U, m.x - w / 2]];
    for (const [align, x, y, left] of spots) {
      if (!claim(left, y - 8 * U, left + w, y + 8 * U)) continue;
      g.textAlign = align; halo(m.name, x, y, "#4a3318"); break;
    }
  }
  if (view.w > 9) return;
  g.textAlign = "center";
  for (const [name, pts] of window.ROADS) {
    const w = g.measureText(name).width;
    for (let i = 1; i < pts.length; i++) {
      const x = X((pts[i - 1][0] + pts[i][0]) / 2), y = Y((pts[i - 1][1] + pts[i][1]) / 2);
      if (offScreen(x, y) || !claim(x - w / 2, y - 8 * U, x + w / 2, y + 8 * U)) continue;
      halo(name, x, y, "#8a6a3c"); break;
    }
  }
}

// Places already visited stay on the map, faintly, where there is room.
function drawVisited(current) {
  const seen = new Set(earlier().map(placeKey).reverse());
  seen.delete(current);
  g.font = `${14 * U}px ${FONT}`; g.textAlign = "left"; g.textBaseline = "middle";
  for (const key of seen) {
    const [lon, lat, name] = P[key], x = X(lon), y = Y(lat);
    const pictured = window.LANDMARKS.some(m => m[3] === name && view.w < m[4] * 1.4);
    const gap = (pictured ? 19 : 8) * U;
    if (!claim(x - 4 * U, y - 9 * U, x + gap + g.measureText(name).width, y + 9 * U)) continue;
    g.fillStyle = "#6b4f2a"; g.beginPath(); g.arc(x, y, 3 * U, 0, 7); g.fill();
    halo(name, x + gap, y, "#6b4f2a");
  }
}

function drawRoute(pts, progress) {
  const xy = pts.map(p => [X(p[0]), Y(p[1])]);
  const lengths = xy.slice(1).map((p, i) => Math.hypot(p[0] - xy[i][0], p[1] - xy[i][1]));
  let left = lengths.reduce((a, b) => a + b, 0) * progress, head = xy[0];
  g.beginPath(); g.moveTo(...head);
  for (let i = 0; i < lengths.length && left > 0; i++) {
    const f = Math.min(1, left / lengths[i]);
    head = [xy[i][0] + (xy[i + 1][0] - xy[i][0]) * f, xy[i][1] + (xy[i + 1][1] - xy[i][1]) * f];
    g.lineTo(...head); left -= lengths[i];
  }
  g.strokeStyle = "#8c2f1b"; g.lineWidth = 3 * U; g.setLineDash([9 * U, 7 * U]); g.stroke(); g.setLineDash([]);
  g.fillStyle = "#8c2f1b";
  g.beginPath(); g.arc(...xy[0], 4 * U, 0, 7); g.fill();
  g.beginPath(); g.arc(...head, 6 * U, 0, 7); g.fill();
}

function drawMarker(key, t, alpha) {
  const [lon, lat, name, doubt] = P[key], x = X(lon), y = Y(lat);
  g.globalAlpha = alpha;
  g.strokeStyle = "#8c2f1b"; g.lineWidth = 2.5 * U;
  g.setLineDash(doubt === 2 ? [5 * U, 5 * U] : []);
  g.beginPath(); g.arc(x, y, (16 + Math.sin(t / 450) * 2.5) * U, 0, 7); g.stroke(); g.setLineDash([]);
  g.fillStyle = "#8c2f1b"; g.beginPath(); g.arc(x, y, 5 * U, 0, 7); g.fill();
  g.font = `bold ${22 * U}px ${FONT}`; g.textAlign = "center"; g.textBaseline = "bottom";
  halo(name, x, y - 24 * U, "#3d2410");
  if (doubt) {
    g.font = `italic ${14 * U}px ${FONT}`; g.textBaseline = "top";
    halo(doubt === 2 ? "location debated" : "traditional site", x, y + 24 * U, "#5c4526");
  }
  g.globalAlpha = 1;
}

function wrap(text, width) {
  const lines = [""];
  for (const word of text.split(" ")) {
    const tried = (lines[lines.length - 1] + " " + word).trim();
    if (g.measureText(tried).width > width && lines[lines.length - 1]) lines.push(word);
    else lines[lines.length - 1] = tried;
  }
  return lines;
}

function drawCaption(e, alpha) {
  const width = Math.min(760 * U, W - 40), inner = width - 56 * U;
  const verse = window.VERSES[e.ref];
  g.font = `${20 * U}px ${FONT}`;
  const body = wrap(e.text, inner);
  g.font = `italic ${19 * U}px ${FONT}`;
  const quote = verse ? wrap(`“${verse}”`, inner) : [];
  const height = (98 + body.length * 28 + (quote.length ? quote.length * 27 + 10 : 0)) * U;
  const x = (W - width) / 2, y = H - height - 28 * U;
  g.globalAlpha = alpha;
  g.fillStyle = "rgba(242,230,196,.95)"; g.fillRect(x, y, width, height);
  g.strokeStyle = "#5c4526"; g.lineWidth = 2 * U; g.strokeRect(x, y, width, height);
  g.lineWidth = U; g.strokeRect(x + 5 * U, y + 5 * U, width - 10 * U, height - 10 * U);
  g.textAlign = "center"; g.textBaseline = "top"; g.fillStyle = "#3d2410";
  let line = y + 16 * U;
  g.font = `bold ${28 * U}px ${FONT}`; g.fillText(e.title, W / 2, line, inner); line += 40 * U;
  g.font = `${20 * U}px ${FONT}`;
  for (const t of body) { g.fillText(t, W / 2, line); line += 28 * U; }
  if (quote.length) {
    line += 10 * U; g.font = `italic ${19 * U}px ${FONT}`;
    for (const t of quote) { g.fillText(t, W / 2, line); line += 27 * U; }
  }
  g.font = `italic ${17 * U}px ${FONT}`; g.fillStyle = "#8c2f1b";
  g.fillText(e.ref, W / 2, line + 8 * U);
  if (verse && window.VERSE_NOTICE) {
    g.font = `${11 * U}px ${FONT}`; g.fillStyle = "#e9dcb6"; g.textBaseline = "bottom";
    g.fillText(window.VERSE_NOTICE, W / 2, H - 6 * U, W - 20);
  }
  g.globalAlpha = 1;
}

function frame(now) {
  const t = (paused ? pausedAt : now) - started;
  const e = EVENTS[index], to = viewFor(e);
  const { travel, draw, total } = timing(e, moving);
  const p = ease(clamp(t / travel, 0, 1));
  // Pull back in the middle of a long glide so the eye can follow it.
  const lift = Math.max(0, Math.hypot(to.x - from.x, to.y - from.y) * 1.1 - Math.max(from.w, to.w) * .4);
  view = {
    x: from.x + (to.x - from.x) * p,
    y: from.y + (to.y - from.y) * p,
    w: Math.exp(Math.log(from.w) * (1 - p) + Math.log(to.w) * p) + lift * Math.sin(Math.PI * p)
  };
  K = Math.cos(view.y * Math.PI / 180);
  S = W / (view.w * K);

  drawLand();
  const key = placeKey(e);
  // The event's own name and marker come first.
  taken = [];
  const [cx, cy] = [X(P[key][0]), Y(P[key][1])];
  claim(cx - 80 * U, cy - 52 * U, cx + 80 * U, cy + 44 * U, true);
  // A visited starting point is named by drawVisited instead.
  if (e.route && !earlier().some(v => placeKey(v) === e.route[0])) {
    const [ax, ay] = [X(routeOf(e)[0][0]), Y(routeOf(e)[0][1])];
    claim(ax - 6 * U, ay - 11 * U, ax + 90 * U, ay + 11 * U, true);
  }
  drawVisited(key);
  drawLandmarks(e);
  const arrived = clamp((t - travel * .7) / 1000, 0, 1);
  let marker = arrived;
  if (e.route) {
    const progress = ease(clamp((t - travel) / draw, 0, 1));
    drawRoute(routeOf(e), progress);
    const start = P[e.route[0]];
    // Name the starting point, unless it is already on the map as a visited place.
    if (start && !earlier().some(v => placeKey(v) === e.route[0])) {
      g.font = `${16 * U}px ${FONT}`; g.textAlign = "left"; g.textBaseline = "middle";
      halo(start[2], X(start[0]) + 9 * U, Y(start[1]), "#3d2410");
    }
    marker = clamp((progress - .9) * 10, 0, 1);
  }
  drawMarker(key, now, marker);
  drawCaption(e, Math.min(arrived, clamp((total - t) / 700, 0, 1)));

  g.textAlign = "right"; g.textBaseline = "top"; g.font = `${14 * U}px ${FONT}`;
  const inBook = EVENTS.filter(v => bookOf(v) === bookOf(e));
  halo(`${bookOf(e)}  ${inBook.indexOf(e) + 1} of ${inBook.length}${paused ? "  (paused)" : ""}`, W - 16 * U, 14 * U, "#5c4526");

  if (!paused && t > total) go(index + 1);
  requestAnimationFrame(frame);
}
requestAnimationFrame(frame);
