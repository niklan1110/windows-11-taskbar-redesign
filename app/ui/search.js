"use strict";
// Search panel: 120ms-debounced search_query, keyboard navigation, open_result,
// AI band with streamed markdown-ish answers + citation chips, disabled mic (F5).

const $ = (id) => document.getElementById(id);
const input = $("query");

let timer = null;
let flat = [];      // rendered items, in display order
let rows = [];      // parallel row elements
let sel = -1;
let lastFiles = []; // file results of the last query (citation candidates)
let aiRaw = "";

const GLYPH = W11_SVG; // shared app/file/folder/web/calc/ai glyphs (bridge.js)

function tileFor(item) {
  const t = document.createElement("span");
  t.className = "tile";
  const name = String(item.title || "").toLowerCase();
  const sub = String(item.subtitle || "").toLowerCase();
  if (item.kind === "file" && sub.startsWith("folder")) {
    t.style.background = "linear-gradient(160deg,#ffffff,#e6ebf0)";
    t.innerHTML = GLYPH.folder;
  } else if (item.kind === "file" && /\.(xlsx|xls|csv)(\s|$)/.test(name)) {
    t.style.background = "linear-gradient(160deg,#2f9157,#14562f)";
    t.innerHTML = GLYPH.file;
  } else {
    t.classList.add("graphite");
    t.innerHTML = item.kind === "app" ? GLYPH.app
      : item.kind === "file" ? GLYPH.file
      : item.kind === "web" ? GLYPH.web
      : item.kind === "calc" ? GLYPH.calc
      : GLYPH.ai;
  }
  return t;
}

function render(items) {
  flat = (Array.isArray(items) ? items : []).slice(0, 10);
  sel = flat.length ? 0 : -1;
  lastFiles = flat.filter((i) => i.kind === "file" && i.path);
  rows = [];
  const hosts = { app: $("apps"), file: $("files"), other: $("other") };
  Object.keys(hosts).forEach((k) => hosts[k].replaceChildren());
  flat.forEach((item) => {
    const host = item.kind === "app" ? hosts.app : item.kind === "file" ? hosts.file : hosts.other;
    const row = document.createElement("div");
    row.className = "row";
    row.appendChild(tileFor(item));
    const title = document.createElement("span");
    title.textContent = item.title || "";
    const sub = document.createElement("span");
    sub.className = "sub";
    sub.textContent = item.subtitle || item.path || "";
    row.appendChild(title);
    row.appendChild(sub);
    const idx = rows.length;
    row.addEventListener("click", (e) => openResult(item, e.ctrlKey || e.metaKey));
    row.addEventListener("mouseenter", () => { sel = idx; paint(); });
    host.appendChild(row);
    rows.push(row);
  });
  [["appsGroup", hosts.app], ["filesGroup", hosts.file], ["otherGroup", hosts.other]]
    .forEach((pair) => { $(pair[0]).hidden = !pair[1].children.length; });
  paint();
}

function paint() {
  rows.forEach((r, i) => r.classList.toggle("sel", i === sel));
}

function move(d) {
  if (!flat.length) return;
  sel = (sel + d + flat.length) % flat.length;
  paint();
  rows[sel].scrollIntoView({ block: "nearest" });
}

function openResult(item, asAdmin) {
  w11invoke("open_result", { item: item, asAdmin: !!asAdmin }).catch(() => {});
}

input.addEventListener("input", () => {
  clearTimeout(timer);
  const q = input.value.trim();
  $("askBtn").hidden = !q;
  if (!q) { render([]); return; }
  timer = setTimeout(() => {
    w11invoke("search_query", { q: q })
      .then((items) => render(items))
      .catch(() => render([]));
  }, 120); // §3.2 budget
});

input.addEventListener("keydown", (e) => {
  if (e.key === "ArrowDown") { e.preventDefault(); move(1); }
  else if (e.key === "ArrowUp") { e.preventDefault(); move(-1); }
  else if (e.key === "Enter") {
    e.preventDefault();
    const it = flat[sel];
    if (it) openResult(it, e.ctrlKey);
    else ask();
  } else if (e.key === "Tab") {
    if (input.value.trim()) { e.preventDefault(); ask(); }
  } else if (e.key === "Escape") {
    w11invoke("close_search", {}).catch(() => {}); // tolerated missing; browser goes back
  }
});

/* ------------------------------------------------------------------- AI band */

w11listen("ai://chunk", (c) => {
  if (!c) return;
  if (c.text) aiRaw += c.text;
  const el = $("aiAnswer");
  el.hidden = false;
  el.innerHTML = w11md(aiRaw);
  if (c.done) cite(aiRaw);
});

// citation chips: file results whose path (or title) shows up in the answer
function cite(text) {
  const host = $("citations");
  host.replaceChildren();
  const seen = {};
  lastFiles.forEach((f) => {
    const hit = (f.path && text.indexOf(f.path) !== -1) || text.indexOf(f.title || "\u0000") !== -1;
    if (hit && !seen[f.title]) {
      seen[f.title] = true;
      const chip = document.createElement("button");
      chip.className = "chip";
      chip.textContent = String(f.path || f.title).split(/[\\/]/).pop();
      chip.title = f.path || f.title;
      chip.addEventListener("click", () => openResult(f, false));
      host.appendChild(chip);
    }
  });
}

async function ask() {
  const q = input.value.trim();
  if (!q) return;
  aiRaw = "";
  $("citations").replaceChildren();
  const el = $("aiAnswer");
  el.hidden = false;
  el.textContent = "";
  try {
    await w11invoke("ai_chat_start", { providerId: null, prompt: q });
  } catch (e) {
    el.textContent = String((e && e.message) || e);
  }
}
$("askBtn").addEventListener("click", ask);

// mic: compiled-in seam, disabled in v1 (core-voice stub)
$("mic").addEventListener("click", async () => {
  try { await w11invoke("voice_start", {}); }
  catch (e) { w11toast(String((e && e.message) || e)); }
});

// provider label follows the active provider in settings
(async () => {
  try {
    const s = await w11invoke("settings_get", {});
    const ps = (s && s.ai && s.ai.providers) || [];
    const p = ps.find((x) => x && x.active) || ps[0];
    if (p) $("providerName").textContent = (p.name || p.kind || "AI") + " \u00b7 " + (p.model || "?");
  } catch (_) { /* keep the static label */ }
})();
