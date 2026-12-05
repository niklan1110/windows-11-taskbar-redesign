"use strict";
// Chrome Bloom bar: data-driven pinned tiles, amber running indicators, custom
// context menus, live clock, tray menu. Polls window_list every 1000ms.

const $ = (id) => document.getElementById(id);
const bar = $("bar"), tilesHost = $("tiles"), pill = $("searchPill"), clock = $("clock");

// Pins live in settings.pins (persisted on Unpin); until the backend knows the
// key we fall back to the four prototype tiles (locked brand colors).
const PINS_DEFAULT = [
  { name: "Report", path: "report.exe", hue: "green" },
  { name: "Chrome", path: "chrome.exe", hue: "chrome" },
  { name: "Explorer", path: "explorer.exe", hue: "folder" },
  { name: "Music", path: "music.exe", hue: "pink" }
];

const HUES = {
  green: { bg: "linear-gradient(160deg,#2f9157,#14562f)", html: '<svg viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2"><rect x="4" y="11" width="3.4" height="9" rx="1"/><rect x="10.3" y="6" width="3.4" height="14" rx="1"/><rect x="16.6" y="2.5" width="3.4" height="17.5" rx="1"/></svg>' },
  chrome: { bg: "conic-gradient(from 30deg,#EA4335 0 33%,#FBBC05 0 66%,#34A853 0)", html: '<span class="chrome-dot"><i></i></span>' },
  folder: { bg: "linear-gradient(160deg,#ffffff,#e6ebf0)", html: W11_SVG.folder },
  pink: { bg: "linear-gradient(150deg,#f472b6,#be185d)", html: '<svg viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2"><path d="M9 18V6l11-2v12"/><circle cx="6" cy="18" r="3"/><circle cx="17" cy="16" r="3"/></svg>' },
  graphite: { bg: "var(--metal-dark)", html: W11_SVG.app }
};

let pins = PINS_DEFAULT.slice();
let winList = [];
let lastSig = "";
const iconCache = {}; // pin path -> base64 PNG dataURL from app_icon

const baseName = (p) => String(p || "").split(/[\\/]/).pop();

function runningWindow(pin) {
  const b = baseName(pin.path).toLowerCase(), n = String(pin.name || "").toLowerCase();
  return winList.find((w) =>
    (b && w.exe_path && baseName(w.exe_path).toLowerCase() === b) ||
    (n && w.title && w.title.toLowerCase().includes(n))
  ) || null;
}

function renderTiles() {
  tilesHost.replaceChildren();
  pins.forEach((pin, i) => {
    const hue = HUES[pin.hue] || HUES.graphite, icon = iconCache[pin.path];
    const b = document.createElement("button");
    b.className = "tile-btn";
    b.style.setProperty("--i", String(i));
    const w = runningWindow(pin);
    b.title = pin.name + (w ? (w.focused ? " (focused)" : " (running)") : "");
    const ic = document.createElement("span");
    ic.className = "ticon";
    if (icon) ic.style.background = 'url("' + icon + '") center / contain no-repeat';
    else { ic.style.background = hue.bg; ic.innerHTML = hue.html; }
    b.appendChild(ic);
    if (w) b.insertAdjacentHTML("beforeend", '<span class="run"></span>');
    b.addEventListener("click", () => tileClick(pin));
    b.addEventListener("contextmenu", (e) => { e.preventDefault(); tileMenu(pin, e); });
    tilesHost.appendChild(b);
  });
  tilesHost.classList.add("seen"); // stagger only on first paint
}

function launch(pin, asAdmin) {
  w11invoke("launch_app", { path: pin.path, args: [], asAdmin: !!asAdmin }).catch(() => {});
  pollWindows();
}

async function tileClick(pin) {
  const w = runningWindow(pin);
  if (!w) return launch(pin, false);
  try {
    if (w.focused) await w11invoke("window_minimize", { id: w.id });
    else await w11invoke("window_focus", { id: w.id });
  } catch (_) { /* backend not there (browser) */ }
  pollWindows();
}

function tileMenu(pin, e) {
  const w = runningWindow(pin);
  w11menu([
    { label: "Open", action: () => launch(pin, false) },
    { label: "Open as administrator", action: () => launch(pin, true) },
    w ? { label: "Close window", action: () => { w11invoke("window_close", { id: w.id }).catch(() => {}); pollWindows(); } } : null,
    "-",
    { label: "Unpin", action: () => unpin(pin) }
  ], e.clientX, e.clientY);
}

async function unpin(pin) {
  pins = pins.filter((p) => p !== pin);
  lastSig = "";
  renderTiles();
  try {
    const s = (await w11invoke("settings_get", {})) || {};
    s.pins = pins.map((p) => ({ name: p.name, path: p.path, hue: p.hue }));
    await w11invoke("settings_set", { settings: s });
  } catch (_) { /* browser demo: unpins for this view only */ }
}

async function pollWindows() {
  let list;
  try { list = await w11invoke("window_list", {}); } catch (_) { return; }
  winList = Array.isArray(list) ? list : [];
  const sig = pins.map((p) => {
    const w = runningWindow(p);
    return w ? w.id + (w.minimized ? "m" : w.focused ? "f" : "r") : "-";
  }).join("|");
  if (sig !== lastSig) { lastSig = sig; renderTiles(); }
}

async function loadIcons() {
  for (const pin of pins) {
    try {
      const d = await w11invoke("app_icon", { path: pin.path, size: 48 });
      if (typeof d === "string" && d) { iconCache[pin.path] = d; renderTiles(); }
    } catch (_) { /* fallback colored tile stays */ }
  }
}

function openSearch() { w11invoke("open_search", {}).catch(() => {}); }
function openSettings() { w11invoke("open_settings", {}).catch(() => {}); }

async function checkUpdates() {
  w11toast("Checking GitHub Releases\u2026");
  try {
    const info = await w11invoke("updater_check", {});
    if (!info) w11toast("No releases published yet \u2014 you are on the latest build.");
    else if (info.update_available) w11toast("Update available: " + info.latest + " \u2014 open Settings to install.");
    else w11toast("You are on the latest build (" + (info.current || "?") + ").");
  } catch (e) { w11toast("Update check failed: " + e); }
}

pill.addEventListener("click", openSearch);
pill.addEventListener("keydown", (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); openSearch(); } });
$("startBtn").addEventListener("click", openSearch);

// right-click on the bar background → system menu
bar.addEventListener("contextmenu", (e) => {
  if (e.target.closest(".tile-btn, .tbtn, .sz")) return; // controls own their clicks
  e.preventDefault();
  w11menu([
    { label: "Search\u2026", action: openSearch },
    { label: "Settings\u2026", action: openSettings },
    { label: "Check for updates\u2026", action: checkUpdates },
    "-",
    { label: "Quit", action: () => { w11invoke("app_quit", {}).catch(() => {}); } }
  ], e.clientX, e.clientY);
});

// live clock, updated every second
const pad = (n) => String(n).padStart(2, "0");
function tick() {
  const d = new Date();
  clock.firstChild.textContent = pad(d.getHours()) + ":" + pad(d.getMinutes());
  clock.querySelector("small").textContent = pad(d.getMonth() + 1) + "/" + pad(d.getDate()) + "/" + d.getFullYear();
}
tick();
setInterval(tick, 1000);

function applyBarSettings(s) {
  const b = (s && s.bar) || {};
  const pos = ["top", "bottom", "left", "right"].includes(b.position) ? b.position : "bottom";
  const align = ["left", "center", "right"].includes(b.alignment) ? b.alignment : "center";
  document.body.dataset.edge = pos;
  document.body.dataset.align = align;
  const group = document.querySelector(".seg-center"), sc = parseFloat(b.scale);
  if (group) group.style.zoom = sc >= 0.75 && sc <= 1.5 ? String(sc) : "1";
}

async function boot() {
  let s = null;
  try { s = await w11invoke("settings_get", {}); } catch (_) { /* defaults */ }
  if (s && Array.isArray(s.pins) && s.pins.length) pins = s.pins.filter((p) => p && p.name);
  applyBarSettings(s || {});
  renderTiles();
  loadIcons();
  pollWindows();
  setInterval(pollWindows, 1000);
}
boot();
