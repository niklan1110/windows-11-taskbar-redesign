"use strict";
// Chrome Bloom bar: data-driven pinned tiles, uncombined labeled buttons for
// every running app (ExplorerPatcher "never combine"), custom context menus,
// live tray state (battery / network / volume via system_status) with real
// system flyouts on click (ExplorerPatcher flyout restoration), Start button
// opens the real Start flyout (Open-Shell parity). Polls window_list every
// 1000ms and system_status every 5000ms.

const $ = (id) => document.getElementById(id);
const bar = $("bar"), tilesHost = $("tiles"), runHost = $("runApps"), pill = $("searchPill"), clock = $("clock");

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
let lastRunSig = "";
const iconCache = {}; // lowercased path -> base64 PNG dataURL from app_icon
const iconTried = new Set(); // paths we already asked app_icon about (cache misses stay gray)
const cycleIdx = {}; // running-group key -> last cycled window index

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
  lastRunSig = ""; // a running group may now be un-pinned and needs its own button
  renderTiles();
  try {
    const s = (await w11invoke("settings_get", {})) || {};
    s.pins = pins.map((p) => ({ name: p.name, path: p.path, hue: p.hue }));
    await w11invoke("settings_set", { settings: s });
  } catch (_) { /* browser demo: unpins for this view only */ }
}

/* ------------------------------------------- uncombined running apps (EP-style) */

// our own panels/windows never get taskbar buttons
function isOurs(w) {
  const p = baseName(w.exe_path).toLowerCase(), t = String(w.title || "").toLowerCase();
  return /win11|taskbar|chrome.?bloom/.test(p) || /taskbar|chrome bloom/.test(t);
}

function groupWindows(list) {
  const groups = [], byKey = new Map();
  (list || []).forEach((w) => {
    if (!w || isOurs(w)) return;
    if (!w.exe_path && !w.title) return;
    const key = w.exe_path ? "e:" + baseName(w.exe_path).toLowerCase() : "t:" + String(w.title).toLowerCase();
    let g = byKey.get(key);
    if (!g) { g = { key, exe: w.exe_path || null, wins: [] }; byKey.set(key, g); groups.push(g); }
    g.wins.push(w);
  });
  return groups;
}

// a group counts as "represented by a pin" when any of its windows matches a
// pin the same way runningWindow() does (exe basename or pin name in title)
function groupIsPinned(g) {
  return pins.some((pin) => {
    const b = baseName(pin.path).toLowerCase(), n = String(pin.name || "").toLowerCase();
    return g.wins.some((w) =>
      (b && w.exe_path && baseName(w.exe_path).toLowerCase() === b) ||
      (n && w.title && w.title.toLowerCase().includes(n)));
  });
}

function buildGroups() {
  return groupWindows(winList).filter((g) => !groupIsPinned(g));
}

const trunc = (s, n) => { s = String(s == null ? "" : s); n = n || 44; return s.length > n ? s.slice(0, n - 1) + "\u2026" : s; };

function renderRun() {
  const groups = buildGroups();
  runHost.replaceChildren();
  groups.forEach((g, i) => {
    const b = document.createElement("button");
    b.className = "tile-btn runbtn";
    b.style.setProperty("--i", String(i));
    if (g.wins.some((w) => w.focused)) b.classList.add("on");
    const rep = g.wins.find((w) => w.focused) || g.wins[0];
    const label = rep.title || baseName(g.exe) || "App";
    b.title = g.wins.length > 1 ? g.wins.map((w) => w.title || label).join("\n") : label;
    const ic = document.createElement("span");
    ic.className = "ticon";
    const icon = g.exe && iconCache[g.exe.toLowerCase()];
    if (icon) ic.style.background = 'url("' + icon + '") center / contain no-repeat';
    else { ic.style.background = HUES.graphite.bg; ic.innerHTML = HUES.graphite.html; }
    b.appendChild(ic);
    const lb = document.createElement("span");
    lb.className = "tlabel";
    lb.textContent = label;
    b.appendChild(lb);
    b.insertAdjacentHTML("beforeend", '<span class="run"></span>'); // always-on running badge
    b.addEventListener("click", () => groupClick(g));
    b.addEventListener("contextmenu", (e) => { e.preventDefault(); groupMenu(g, e); });
    runHost.appendChild(b);
    if (g.exe) loadRunIcon(g.exe);
  });
  runHost.classList.add("seen");
}

function loadRunIcon(exe) {
  const key = exe.toLowerCase();
  if (iconCache[key] || iconTried.has(key)) return;
  iconTried.add(key);
  w11invoke("app_icon", { path: exe, size: 48 })
    .then((d) => { if (typeof d === "string" && d) { iconCache[key] = d; lastRunSig = ""; pollWindows(); } })
    .catch(() => { /* graphite fallback tile stays */ });
}

// EP click semantics: >1 window cycles focus through the group; a single
// focused window minimizes, a single unfocused one restores/focuses.
async function groupClick(g) {
  try {
    if (g.wins.length > 1) {
      const n = g.wins.length;
      const cur = g.wins.findIndex((w) => w.focused);
      const i = ((cur >= 0 ? cur : (cycleIdx[g.key] == null ? -1 : cycleIdx[g.key])) + 1) % n;
      cycleIdx[g.key] = i;
      await w11invoke("window_focus", { id: g.wins[i].id });
    } else {
      const w = g.wins[0];
      if (w.focused) await w11invoke("window_minimize", { id: w.id });
      else await w11invoke("window_focus", { id: w.id });
    }
  } catch (_) { /* backend not there (browser) */ }
  pollWindows();
}

// EP right-click: thumbnail-less jump list — one entry per window + Close all
function groupMenu(g, e) {
  const items = g.wins.map((w) => ({
    label: trunc(w.title || baseName(g.exe) || "Window"),
    action: () => { w11invoke("window_focus", { id: w.id }).catch(() => {}); pollWindows(); }
  }));
  items.push("-", {
    label: "Close all windows",
    action: () => {
      g.wins.forEach((w) => w11invoke("window_close", { id: w.id }).catch(() => {}));
      delete cycleIdx[g.key];
      pollWindows();
    }
  });
  w11menu(items, e.clientX, e.clientY);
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
  const rsig = buildGroups().map((g) =>
    g.key + ":" + g.wins.map((w) => w.id + (w.focused ? "f" : w.minimized ? "m" : "r")).join(",")
  ).join("#");
  if (rsig !== lastRunSig) { lastRunSig = rsig; renderRun(); }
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

// System flyouts (ExplorerPatcher / Open-Shell restoration). Missing command
// in plain-browser mode or older builds resolves via mock / is swallowed here.
function openFlyout(kind) { w11invoke("open_flyout", { kind }).catch(() => {}); }

// Open-Shell parity: the Start button opens the real Start flyout
$("startBtn").addEventListener("click", () => openFlyout("start"));

// tray clicks → real system flyouts
$("trayVol").addEventListener("click", () => openFlyout("volume_mixer"));
$("trayNet").addEventListener("click", () => openFlyout("quick_settings"));
$("trayBatt").addEventListener("click", () => openFlyout("power"));
$("trayHidden").addEventListener("click", () =>
  w11toast("Third-party tray mirroring is planned \u2014 not in this build"));

// right-click on the bar background → full system menu (TaskbarX / EP parity)
bar.addEventListener("contextmenu", (e) => {
  if (e.target.closest(".tile-btn, .tbtn, .sz")) return; // controls own their clicks
  e.preventDefault();
  w11menu([
    { label: "Search\u2026", action: openSearch },
    { label: "Windows Search", action: () => openFlyout("search") },
    { label: "Task View", action: () => openFlyout("task_view") },
    { label: "Quick Settings", action: () => openFlyout("quick_settings") },
    "-",
    { label: "Volume Mixer", action: () => openFlyout("volume_mixer") },
    { label: "Task Manager", action: () => openFlyout("task_manager") },
    "-",
    { label: "Taskbar settings\u2026", action: () => openFlyout("taskbar_settings") },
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

/* ------------------------------------------------------- live tray state */

// system_status: {battery: {has_battery, percent, charging}|null,
//                 network_connected, volume: {percent, muted}|null}
async function pollStatus() {
  let s;
  try { s = await w11invoke("system_status", {}); } catch (_) { return; }
  if (!s || typeof s !== "object") return;
  // battery: proportional fill, red at <=20% on battery, bolt while charging,
  // whole button hidden on desktops (battery === null)
  const battBtn = $("trayBatt"), b = s.battery;
  if (battBtn) {
    if (!b || !b.has_battery) battBtn.classList.add("hidden");
    else {
      battBtn.classList.remove("hidden");
      const pct = Math.max(0, Math.min(100, Number(b.percent) || 0));
      const fill = $("battFill");
      if (fill) {
        fill.setAttribute("width", String(Math.max(1, Math.round(10 * pct / 100)))); // rect x=4 width=10
        fill.setAttribute("fill", pct <= 20 && !b.charging ? "#ef4444" : "#ea580c");
      }
      const bolt = $("battBolt");
      if (bolt) bolt.classList.toggle("hidden", !b.charging);
      battBtn.title = "Battery \u00b7 " + pct + "%" + (b.charging ? " \u00b7 charging" : "");
    }
  }
  // network: wifi vs wifi-off
  const netOn = $("netOn"), netOff = $("netOff");
  if (netOn && netOff) {
    const up = !!s.network_connected;
    netOn.classList.toggle("hidden", !up);
    netOff.classList.toggle("hidden", up);
    const nb = $("trayNet");
    if (nb) nb.title = up ? "Network \u00b7 connected" : "Network \u00b7 offline";
  }
  // volume: speaker vs speaker-muted (muted also tints the glyph red)
  const volOn = $("volOn"), volMuted = $("volMuted"), volBtn = $("trayVol");
  if (volOn && volMuted) {
    const muted = !s.volume || !!s.volume.muted;
    volOn.classList.toggle("hidden", muted);
    volMuted.classList.toggle("hidden", !muted);
    if (volBtn) {
      volBtn.classList.toggle("muted", muted);
      volBtn.title = muted ? "Volume \u00b7 muted" : "Volume \u00b7 " + (s.volume && s.volume.percent) + "%";
    }
  }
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
  pollStatus();
  setInterval(pollStatus, 5000);
}
boot();
