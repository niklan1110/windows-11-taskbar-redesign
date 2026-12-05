// Shared bridge for the Chrome Bloom UI (bar / search / settings). Tauri v2
// exposes window.__TAURI__ only when app.withGlobalTauri is on, so we detect it
// lazily; when absent (plain-browser visual dev) every command falls back to
// plausible fixtures and events emit from the mock.
"use strict";

const w11tauri = window.__TAURI__ || null;
const w11hasTauri = () => !!w11tauri;
const jclone = (o) => JSON.parse(JSON.stringify(o));

function w11invoke(cmd, args) {
  if (w11tauri) return w11tauri.core.invoke(cmd, args || {});
  return Promise.resolve().then(() => w11MockInvoke(cmd, args || {}));
}

function w11listen(event, handler) {
  if (w11tauri) return w11tauri.event.listen(event, (e) => handler(e.payload));
  (w11Mock.events[event] || (w11Mock.events[event] = [])).push(handler);
  return Promise.resolve(() => {
    const hs = w11Mock.events[event] || [], i = hs.indexOf(handler);
    if (i >= 0) hs.splice(i, 1);
  });
}

function w11emitMock(event, payload) {
  (w11Mock.events[event] || []).slice().forEach((h) => { try { h(payload); } catch (_) {} });
}

/* ------------------------------------------------------------------ shared UI */

function w11toast(msg, ms) { // dark slab toast, auto-dismissing
  const t = document.createElement("div");
  t.className = "toast";
  t.textContent = msg;
  document.body.appendChild(t);
  setTimeout(() => { t.classList.add("out"); setTimeout(() => t.remove(), 240); }, ms || 3200);
}

// custom dark context menu; items: null (skip), "-" (separator), {label, action}
function w11menu(items, x, y) {
  document.querySelectorAll(".menu").forEach((m) => m.remove());
  const menu = document.createElement("div");
  menu.className = "menu";
  items.filter(Boolean).forEach((it) => {
    if (it === "-") { menu.appendChild(document.createElement("hr")); return; }
    const b = document.createElement("button");
    b.textContent = it.label;
    b.addEventListener("click", () => { close(); if (it.action) it.action(); });
    menu.appendChild(b);
  });
  menu.style.left = menu.style.top = "0px";
  document.body.appendChild(menu);
  const r = menu.getBoundingClientRect();
  menu.style.left = Math.max(6, Math.min(x, window.innerWidth - r.width - 6)) + "px";
  menu.style.top = Math.max(6, Math.min(y, window.innerHeight - r.height - 6)) + "px";
  const close = () => menu.remove();
  setTimeout(() => {
    const away = (e) => { if (!menu.contains(e.target)) kill(); };
    const key = (e) => { if (e.key === "Escape") kill(); };
    const kill = () => { window.removeEventListener("pointerdown", away); window.removeEventListener("keydown", key); close(); };
    window.addEventListener("pointerdown", away);
    window.addEventListener("keydown", key);
  }, 0);
  return menu;
}

// tiny markdown: escape, then **bold**, `code`, "## " headings, "- " lists
function w11md(src) {
  return String(src == null ? "" : src)
    .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    .replace(/\*\*([^*\n]+)\*\*/g, "<b>$1</b>")
    .replace(/`([^`\n]+)`/g, "<code>$1</code>")
    .replace(/^#{1,4} +(.+)$/gm, "<b>$1</b>")
    .replace(/^[-*] +(.+)$/gm, "\u2022 $1");
}

// shared SVG glyphs (bar tiles + search rows)
const W11_SVG = {
  app: '<svg viewBox="0 0 24 24" fill="none" stroke="#d5dde4" stroke-width="1.8"><rect x="3.5" y="4.5" width="17" height="15" rx="2.5"/><path d="M3.5 9h17"/></svg>',
  file: '<svg viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2"><path d="M6 3h9l3.5 3.5V21H6z"/><path d="M9 10.5h6M9 14h6"/></svg>',
  folder: '<svg viewBox="0 0 24 24" fill="#F4B400" stroke="#c98a00" stroke-width="1"><path d="M3 7c0-1.1.9-2 2-2h4.2l2 2H19c1.1 0 2 .9 2 2v8c0 1.1-.9 2-2 2H5c-1.1 0-2-.9-2-2z"/></svg>',
  web: '<svg viewBox="0 0 24 24" fill="none" stroke="#d5dde4" stroke-width="1.8"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a15 15 0 0 1 0 18M12 3a15 15 0 0 0 0 18"/></svg>',
  calc: '<svg viewBox="0 0 24 24" fill="none" stroke="#d5dde4" stroke-width="1.8"><rect x="5" y="3" width="14" height="18" rx="2.5"/><path d="M8.5 7.5h7M9 12h.01M12 12h.01M15 12h.01M9 16h.01M12 16h.01M15 16h.01"/></svg>',
  ai: '<svg viewBox="0 0 24 24" fill="none" stroke="#fb923c" stroke-width="1.8"><path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z"/></svg>'
};

/* --------------------------------------------------------------------- mock */

// mirrors the core-settings schema (owned elsewhere; the UI reads defensively).
// `pins` is a bar-local key, see bar.js defaults.
const W11_DEFAULT_SETTINGS = {
  theme: { variant: "chrome-bloom", transparency: 0.92 },
  bar: { position: "bottom", alignment: "center", scale: 1, auto_hide: false },
  tray: { mode: "mirror" },
  search: { sources: ["apps", "files"], web_opt_in: false },
  ai: { providers: [
    { id: "ollama-local", name: "Ollama", kind: "ollama", base_url: "http://127.0.0.1:11434", model: "llama3.1", active: true },
    { id: "openai-main", name: "OpenAI", kind: "openai", base_url: "https://api.openai.com/v1", model: "gpt-4o-mini", active: false }
  ] },
  updates: { auto_check: false },
  hotkeys: { search: "Alt+S" }
};

const w11Mock = {
  events: {},
  settings: null,
  nextWinId: 500,
  windows: [
    { id: 1001, title: "Report \u2014 Q4 \u00b7 Financial Reports", process_id: 4212, minimized: false, focused: true, exe_path: "C:\\Program Files\\Office\\report.exe" },
    { id: 1002, title: "Google Chrome", process_id: 8140, minimized: false, focused: false, exe_path: "C:\\Program Files\\Google\\Chrome\\chrome.exe" },
    { id: 1003, title: "architecture.md \u2014 editor", process_id: 6620, minimized: false, focused: false, exe_path: "C:\\Program Files\\Editor\\editor.exe" },
    { id: 1004, title: "Now playing \u2014 Night Bloom", process_id: 9077, minimized: true, focused: false, exe_path: "C:\\Program Files\\Music\\music.exe" }
  ]
};

function w11MockCalc(expr) {
  const s = String(expr || "").trim();
  if (!/^[\d\s+\-*/().^%]+$/.test(s) || !/\d/.test(s) || !/[+\-*/^%]/.test(s)) return null;
  try {
    const v = Function('"use strict";return (' + s.replace(/\^/g, "**") + ")")();
    return typeof v === "number" && isFinite(v) ? String(Math.round(v * 1e10) / 1e10) : null;
  } catch (_) { return null; }
}

function w11MockSearch(q) {
  const ql = String(q || "").toLowerCase().trim();
  if (!ql) return [];
  const out = [];
  const calc = w11MockCalc(q);
  if (calc !== null) out.push({ kind: "calc", title: q.trim() + " = " + calc, subtitle: "Calculator", path: null, score: 999 });
  const cat = [
    { kind: "app", title: "Google Chrome", subtitle: "Pinned \u00b7 Enter to open", path: "C:\\Program Files\\Google\\Chrome\\chrome.exe", score: 900 },
    { kind: "app", title: "Report \u2014 Q4", subtitle: "Financial Reports \u00b7 Recent", path: null, score: 860 },
    { kind: "file", title: "quarterly-report-final.xlsx", subtitle: "Documents \u00b7 2 h ago", path: "C:\\Users\\dev\\Documents\\quarterly-report-final.xlsx", score: 800 },
    { kind: "file", title: "report_assets", subtitle: "Folder \u00b7 41 items", path: "C:\\Users\\dev\\Documents\\report_assets", score: 700 }
  ];
  const hits = cat.filter((i) => i.title.toLowerCase().includes(ql) || (i.subtitle || "").toLowerCase().includes(ql));
  out.push.apply(out, hits.length ? hits : cat);
  const s = w11Mock.settings || W11_DEFAULT_SETTINGS;
  if (s.search && s.search.web_opt_in)
    out.push({ kind: "web", title: q.trim() + " \u2014 web search", subtitle: "Opens in your browser", path: null, score: 400 });
  return out.slice(0, 8);
}

function w11MockAI() {
  const text = "Based on **quarterly-report-final.xlsx** (C:\\Users\\dev\\Documents\\quarterly-report-final.xlsx), revenue grew 12% QoQ.\n\nRisks:\n- `churn` up 3 points in SMB\n- late handoff of C:\\Users\\dev\\Documents\\report_assets";
  const words = text.match(/\S+\s*/g) || [], chunks = [];
  for (let i = 0; i < words.length; i += 6) chunks.push(words.slice(i, i + 6).join(""));
  let i = 0;
  const step = () => {
    if (i < chunks.length) { w11emitMock("ai://chunk", { provider: "Ollama", text: chunks[i++], done: false }); setTimeout(step, 90); }
    else w11emitMock("ai://chunk", { provider: "Ollama", text: "", done: true });
  };
  setTimeout(step, 120);
}

function w11MockDownload() {
  const total = 48500000;
  return new Promise((resolve) => {
    let done = 0;
    const step = () => {
      done = Math.min(total, done + total / 14);
      w11emitMock("updater://progress", { done: done, total: total });
      if (done < total) setTimeout(step, 70);
      else resolve("C:\\Users\\dev\\AppData\\Local\\win11-taskbar-redesign\\updates\\Win11TaskbarRedesign_0.2.0_x64-portable.exe");
    };
    setTimeout(step, 70);
  });
}

function w11MockInvoke(cmd, a) {
  w11Mock.settings = w11Mock.settings || jclone(W11_DEFAULT_SETTINGS);
  switch (cmd) {
    case "settings_get": return jclone(w11Mock.settings);
    case "settings_set": w11Mock.settings = jclone(a.settings || {}); return jclone(w11Mock.settings);
    case "search_query": return w11MockSearch(a.q);
    case "calc_eval": return w11MockCalc(a.expr);
    case "open_result":
    case "launch_app": {
      const path = cmd === "open_result" ? (a.item && a.item.path) : a.path;
      const title = cmd === "open_result" ? (a.item && a.item.title) : String(path || "").split(/[\\/]/).pop();
      if (path && !w11Mock.windows.some((w) => w.exe_path === path))
        w11Mock.windows.push({ id: w11Mock.nextWinId, title: title || "New window", process_id: 1000 + w11Mock.nextWinId++, minimized: false, focused: false, exe_path: path });
      return null;
    }
    case "window_list": return jclone(w11Mock.windows);
    case "window_focus": w11Mock.windows.forEach((w) => { w.focused = w.id === a.id; if (w.id === a.id) w.minimized = false; }); return null;
    case "window_minimize": w11Mock.windows.forEach((w) => { if (w.id === a.id) { w.minimized = true; w.focused = false; } }); return null;
    case "window_close": w11Mock.windows = w11Mock.windows.filter((w) => w.id !== a.id); return null;
    case "app_icon": return null; // null => fallback colored tile
    case "ai_chat_start": w11MockAI(); return null;
    case "updater_check": return {
      current: "0.1.0", latest: "0.2.0", update_available: true,
      changelog: "## 0.2.0\n\n- **Running bars** follow minimized windows\n- Search: inline `calc` answers under Other\n- Settings: per-section **Apply**",
      asset: "Win11TaskbarRedesign_0.2.0_x64-portable.exe"
    };
    case "updater_download": return w11MockDownload();
    case "updater_install": return { status: "would_install", note: "verified file staged (dev box)" };
    case "set_provider_key": return null;
    case "system_status": return {
      battery: { has_battery: true, percent: 68, charging: false },
      network_connected: true,
      volume: { percent: 42, muted: false }
    };
    case "open_flyout": return null; // host would open the real system flyout
    case "voice_start": throw new Error("voice is out of v1 scope");
    case "open_search": window.location.href = "search.html"; return null;
    case "open_settings": window.location.href = "settings.html"; return null;
    case "close_search": if (window.history.length > 1) window.history.back(); return null;
    case "app_quit": return null;
    default: throw new Error("unknown command: " + cmd);
  }
}
