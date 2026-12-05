"use strict";
// Settings: live-load settings_get, per-section Apply -> settings_set with the
// merged object, AI provider CRUD, updater flow. All reads are defensive: the
// schema is owned by core-settings and any key may be missing.

const $ = (id) => document.getElementById(id);
let S = null;         // last loaded/merged settings object

const jcl = (o) => JSON.parse(JSON.stringify(o));
const num = (v, d) => (typeof v === "number" && isFinite(v) ? v : d);
const str = (v, d) => (typeof v === "string" && v ? v : d);
const bl = (v, d) => (typeof v === "boolean" ? v : d);
const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));
const oneOf = (v, opts, d) => (opts.indexOf(v) !== -1 ? v : d);

function fmtRange(id) {
  $(id + "Out").textContent = id === "barScale"
    ? Number($(id).value).toFixed(2) + "\u00d7"
    : Math.round(Number($(id).value) * 100) + "%";
}
function setRange(id, v) { $(id).value = String(v); fmtRange(id); }
["themeTransparency", "barScale"].forEach((id) => $(id).addEventListener("input", () => fmtRange(id)));

async function load() {
  let loaded = null;
  try { loaded = await w11invoke("settings_get", {}); } catch (_) { /* browser */ }
  S = Object.assign(jcl(W11_DEFAULT_SETTINGS), loaded && typeof loaded === "object" ? loaded : {});
  const th = S.theme || {}, b = S.bar || {}, se = S.search || {}, up = S.updates || {}, hk = S.hotkeys || {};
  $("themeVariant").value = oneOf(th.variant, ["chrome-bloom", "chrome-bloom-light"], "chrome-bloom");
  setRange("themeTransparency", clamp(num(th.transparency, 0.92), 0.6, 1));
  $("barPosition").value = oneOf(b.position, ["bottom", "top", "left", "right"], "bottom");
  $("barAlignment").value = oneOf(b.alignment, ["center", "left", "right"], "center");
  setRange("barScale", clamp(Math.round(num(b.scale, 1) / 0.25) * 0.25, 0.75, 1.5));
  $("barAutoHide").checked = bl(b.auto_hide, false);
  const src = Array.isArray(se.sources) ? se.sources : ["apps", "files"];
  $("srcApps").checked = src.indexOf("apps") !== -1;
  $("srcFiles").checked = src.indexOf("files") !== -1;
  $("webOptIn").checked = bl(se.web_opt_in, false);
  $("autoCheck").checked = bl(up.auto_check, false);
  $("hotkeySearch").value = str(hk.search, "Alt+S");
  $("currentVersion").textContent = "v" + str(up.current, "0.1.0");
  renderProviders();
}

/* ------------------------------------------------------------- AI providers */

function tdWith(el, cls) { const td = document.createElement("td"); if (cls) td.style.textAlign = cls; td.appendChild(el); return td; }
function mkInput(cls, value, type, ph) {
  const el = document.createElement("input");
  el.type = type || "text"; el.className = cls; el.value = str(value, ""); el.placeholder = ph || "";
  return el;
}
function tdInput(cls, value, ph) { return tdWith(mkInput(cls, value, "text", ph)); }
function tdSelect(cls, value, opts) {
  const el = document.createElement("select");
  el.className = cls;
  opts.forEach((o) => { const op = document.createElement("option"); op.value = op.textContent = o; el.appendChild(op); });
  el.value = oneOf(str(value, opts[0]), opts, opts[0]);
  return tdWith(el);
}
// write-only key: goes straight to set_provider_key (tolerated missing), never
// stored in the settings object, cleared right after the attempt.
function tdKey(p) {
  const el = mkInput("key", "", "password", "write-only");
  el.autocomplete = "new-password";
  el.addEventListener("change", () => {
    const key = el.value;
    el.value = "";
    if (!key) return;
    w11invoke("set_provider_key", { providerId: p.id || p.name, key: key })
      .then(() => w11toast("API key stored in Credential Manager."))
      .catch(() => {});
  });
  return tdWith(el);
}
function tdActive(on) {
  const el = document.createElement("input");
  el.type = "radio"; el.name = "activeProv"; el.className = "active"; el.checked = !!on;
  return tdWith(el, "center");
}
function tdDel() {
  const b = document.createElement("button");
  b.className = "del"; b.textContent = "\u00d7"; b.title = "Delete provider";
  const td = tdWith(b);
  b.addEventListener("click", () => td.remove());
  return td;
}

function renderProviders() {
  const tb = $("provBody");
  tb.replaceChildren();
  ((S.ai && Array.isArray(S.ai.providers)) ? S.ai.providers : []).forEach((p) => {
    const tr = document.createElement("tr");
    tr.dataset.id = str(p.id, "");
    tr.append(tdInput("name", p.name, "Name"), tdSelect("kind", p.kind, ["openai", "ollama"]),
      tdInput("base_url", p.base_url, "http://\u2026"), tdInput("model", p.model, "model"),
      tdKey(p), tdActive(!!p.active), tdDel());
    tb.appendChild(tr);
  });
}

function collectProviders() {
  const rows = Array.prototype.slice.call($("provBody").querySelectorAll("tr"));
  S.ai = S.ai || {};
  S.ai.providers = rows.map((tr, i) => ({
    id: tr.dataset.id || ("p" + Date.now().toString(36) + i),
    name: tr.querySelector(".name").value.trim(),
    kind: tr.querySelector(".kind").value,
    base_url: tr.querySelector(".base_url").value.trim(),
    model: tr.querySelector(".model").value.trim()
  }));
  const on = rows.findIndex((tr) => tr.querySelector(".active").checked);
  S.ai.providers.forEach((p, i) => { p.active = i === on; });
  return S.ai.providers;
}

$("addProv").addEventListener("click", () => {
  collectProviders();
  S.ai.providers.push({ id: "p" + Date.now().toString(36), name: "New provider",
    kind: "ollama", base_url: "http://127.0.0.1:11434", model: "llama3.1", active: false });
  renderProviders();
});

/* ------------------------------------------------------------------ sections */

const APPLY = {
  appearance() { S.theme = Object.assign(S.theme || {}, { variant: $("themeVariant").value, transparency: parseFloat($("themeTransparency").value) }); },
  bar() { S.bar = Object.assign(S.bar || {}, { position: $("barPosition").value, alignment: $("barAlignment").value, scale: parseFloat($("barScale").value), auto_hide: $("barAutoHide").checked }); },
  search() { S.search = Object.assign(S.search || {}, { sources: [$("srcApps").checked && "apps", $("srcFiles").checked && "files"].filter(Boolean), web_opt_in: $("webOptIn").checked }); },
  ai() { collectProviders(); },
  updates() { S.updates = Object.assign(S.updates || {}, { auto_check: $("autoCheck").checked }); },
  hotkeys() { S.hotkeys = Object.assign(S.hotkeys || {}, { search: $("hotkeySearch").value.trim() || "Alt+S" }); }
};

document.querySelectorAll("[data-apply]").forEach((btn) => {
  btn.addEventListener("click", async () => {
    const sec = btn.dataset.apply;
    if (APPLY[sec]) APPLY[sec]();
    try {
      const saved = await w11invoke("settings_set", { settings: S });
      if (saved && typeof saved === "object") S = Object.assign(S, saved);
      w11toast("Saved \u2014 " + sec + ".");
    } catch (_) {
      w11toast("Could not save \u2014 open inside the desktop app to persist.");
    }
  });
});

// left nav: one section visible at a time
$("nav").addEventListener("click", (e) => {
  const b = e.target.closest("button[data-sec]");
  if (!b) return;
  Array.prototype.forEach.call($("nav").querySelectorAll("button"), (x) => x.classList.toggle("on", x === b));
  document.querySelectorAll(".sections > section").forEach((s) => { s.hidden = s.dataset.sec !== b.dataset.sec; });
});

/* ------------------------------------------------------------------- updates */

function updateStatus(msg) { $("updateStatus").textContent = msg; }

w11listen("updater://progress", (p) => {
  if (p && p.total > 0) $("progressBar").style.width = ((p.done / p.total) * 100).toFixed(1) + "%";
});

$("checkBtn").addEventListener("click", async () => {
  updateStatus("Checking GitHub Releases\u2026");
  try {
    const info = await w11invoke("updater_check", {});
    if (!info) { $("currentVersion").textContent = "v0.1.0"; updateStatus("No releases published yet \u2014 you are on the latest build."); return; }
    $("currentVersion").textContent = "v" + str(info.current, "?");
    const cl = $("changelog");
    cl.hidden = false;
    cl.innerHTML = w11md(info.changelog || "(no changelog)");
    if (info.update_available) {
      updateStatus("Update available: " + info.latest + " (" + (info.asset || "no asset") + ")");
      $("downloadBtn").disabled = false;
      $("installBtn").disabled = true;
    } else {
      updateStatus("Up to date (" + (info.latest || "?") + ").");
    }
  } catch (e) { updateStatus("Check failed: " + e); }
});

$("downloadBtn").addEventListener("click", async () => {
  updateStatus("Downloading\u2026");
  $("progressBar").style.width = "0%";
  try {
    const file = await w11invoke("updater_download", {});
    $("progressBar").style.width = "100%";
    updateStatus("Downloaded and SHA-256 verified: " + file);
    $("installBtn").disabled = false;
  } catch (e) {
    updateStatus("Refused: " + e + " \u2014 nothing was installed.");
    $("installBtn").disabled = true;
  }
});

$("installBtn").addEventListener("click", async () => {
  try {
    const out = await w11invoke("updater_install", {});
    const st = (out && out.status) || "unknown";
    if (st === "swapped") { updateStatus("Installed \u2014 restarting\u2026"); w11toast("Update installed \u2014 restarting\u2026"); }
    else { updateStatus("Verified file staged (" + st + "): " + ((out && out.note) || st)); w11toast("Update staged \u2014 " + st + "."); }
  } catch (e) { updateStatus("Install failed: " + e); }
});

load();
