// Shared Tauri bridge: invoke + listen with graceful degradation in a plain
// browser (no __TAURI__ → demo fallbacks keep the pages usable standalone).
"use strict";

const w11hasTauri = () => typeof window.__TAURI__ !== "undefined";

async function w11invoke(cmd, args) {
  if (!w11hasTauri()) throw new Error("not running inside Tauri");
  return window.__TAURI__.core.invoke(cmd, args);
}

function w11listen(event, handler) {
  if (!w11hasTauri()) return Promise.resolve(() => {});
  return window.__TAURI__.event.listen(event, (e) => handler(e.payload));
}
