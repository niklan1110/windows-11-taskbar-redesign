#!/usr/bin/env node
// List every relative link and input path that does not resolve. Exit 1 if there are any.
// Node/Bun port of links.py for environments without Python (same checks, same exit codes).
//
// Run from anywhere:
//   node _tools/links.mjs [ROOT] [--skip FOLDER ...]
// ROOT defaults to the folder that holds _tools/.
//
// Checks every .md file outside dot-folders, node_modules/, _archive/, _templates/, raw and any
// folder named with --skip:
//   - markdown links [text](path), .md paths in consumes:/produces: frontmatter, and import
//     lines such as @AGENTS.md. Web links, #anchors, {placeholders} and [[wikilinks]] are skipped.
//   - backticked paths in list items under an Inputs heading, relative to the file or to ROOT.
//     A reference (every-run) input must exist; any other input passes if its folder exists.
// Fenced code blocks are skipped.
import { readFileSync, readdirSync, statSync, existsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const SKIP = new Set(["node_modules", "_archive", "_templates", "raw"]);
const LINK = /\[[^\]]*\]\((<[^>]+>|[^)\s]+)\)/g;
const TICK = /`([^`\s]+)`/g;
const HEADING = /^(#{1,6})\s+(.*?)\s*#*\s*$/;
const IMPORT = /^@(\S+\.md)\s*$/;

const args = process.argv.slice(2);
const skip = new Set(SKIP);
while (true) {
  const i = args.indexOf("--skip");
  if (i === -1) break;
  skip.add(args[i + 1]);
  args.splice(i, 2);
}
const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(args[0] ?? join(here, ".."));

function walk(dir, relParts, out) {
  for (const ent of readdirSync(dir, { withFileTypes: true })) {
    const parts = [...relParts, ent.name];
    if (ent.isDirectory()) {
      if (ent.name.startsWith(".") || skip.has(ent.name)) continue;
      walk(join(dir, ent.name), parts, out);
    } else if (ent.name.endsWith(".md")) {
      out.push({ file: join(dir, ent.name), rel: parts.join("/") });
    }
  }
  return out;
}

function* linesOutsideFences(body) {
  let fence = null;
  for (const line of body.split(/\r?\n/)) {
    const s = line.trimStart();
    if (s.startsWith("```") || s.startsWith("~~~")) {
      const mark = s.slice(0, 3);
      fence = fence === mark ? null : (fence || mark);
      continue;
    }
    if (fence === null) yield line;
  }
}

function splitFrontMatter(text) {
  if (text.startsWith("---")) {
    const end = text.indexOf("\n---", 3);
    if (end !== -1) return [text.slice(3, end), text.slice(end + 4)];
  }
  return ["", text];
}

function looksLikePath(s) {
  if (/[{}<>*?|]/.test(s) || /^[a-z]+:/i.test(s)) return false;
  return s.includes("/") || /\.\w{1,5}$/.test(s);
}

const broken = [];
let checked = 0;

function link(file, rel, target) {
  if (/^[a-z]+:/i.test(target) || target.startsWith("#") || target.includes("{")) return;
  checked++;
  const clean = decodeURIComponent(target.split("#")[0]);
  if (!existsSync(resolve(dirname(file), clean))) broken.push(`${rel}: ${target}`);
}

const files = walk(root, [], []).sort((a, b) => a.rel.localeCompare(b.rel));
for (const { file, rel } of files) {
  const text = readFileSync(file, "utf8").replace(/^\uFEFF/, "");
  const [front, body] = splitFrontMatter(text);
  for (const m of front.matchAll(/^(?:consumes|produces):\s*(.+)$/gm))
    for (const t of m[1].matchAll(/[^\s[\],"']+\.md\b/g)) link(file, rel, t[0]);
  const fileDir = dirname(file);
  let inInputs = false;
  for (const line of linesOutsideFences(body)) {
    const h = HEADING.exec(line);
    if (h) { inInputs = h[2].trim().toLowerCase() === "inputs"; continue; }
    const imp = IMPORT.exec(line.trim());
    if (imp && !/^(~|\/|[A-Za-z]:)/.test(imp[1])) link(file, rel, imp[1]);
    for (const m of line.matchAll(LINK))
      link(file, rel, m[1].startsWith("<") ? m[1].slice(1, -1) : m[1]);
    if (inInputs && /^\s*[-*]\s/.test(line)) {
      const strict = line.toLowerCase().includes("reference");
      for (const m of line.matchAll(TICK)) {
        const p = m[1];
        if (!looksLikePath(p)) continue;
        checked++;
        const hits = [resolve(fileDir, p), resolve(root, p)];
        const ok = hits.some((h) =>
          existsSync(h) || (!strict && existsSync(dirname(h)) && statSync(dirname(h)).isDirectory()));
        if (!ok) broken.push(`${rel}: input \`${p}\``);
      }
    }
  }
}

for (const b of broken) console.log(b);
console.log(`${files.length} files, ${checked} links and inputs checked, ${broken.length} broken`);
process.exit(broken.length ? 1 : 0);
