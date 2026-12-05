---
concept: aurora-console
title: Aurora Console (hybrid: Aurora × Terminal Noir)
status: draft
parent: aurora-glass
references:
  - stages/02_design/output/concepts/concept-aurora-glass.md  (base direction)
  - https://21st.dev/@ddoemonn/components/command-palette
  - https://superset.sh (Refero style: Superset — terminals with stage lighting)
axes:
  layout: same floating pill bar, but search opens as a center-top command palette, not a bottom slab
  typography: JetBrains Mono everywhere; uppercase 11px section labels at 0.2em tracking
  color: aurora night canvas kept; UI goes matte #0d0d10 with burnt-orange #e8804a only
  motion: aurora spring panel entry kept, rows snap without bounce; block caret
  material: opaque console slabs (no blur) over the aurora wallpaper — depth from shadow only
feasibility: high — blur removed from UI surfaces (only wallpaper is colorful), mono font bundled
---
# Aurora Console — design concept (hybrid)

## The idea in three sentences
Keeps Aurora's midnight canvas but moves the UI into Terminal Noir's console discipline: the pill bar and palette go opaque matte black with burnt-orange mono labels, like Superset's stage-lit terminal bolted onto the aurora desktop. Search opens as a command palette with `>` prompt, fuzzy highlights and "no mouse required" footer. For owners who loved Aurora's mood but found its glass too soft for daily driving.

## Anatomy
| Element | Treatment | Reference |
|---|---|---|
| taskbar bar | floating pill, opaque rgba(12,12,16,.96), 14px radius, hairline #26262e, orange active underline with glow | Superset |
| tray / clock | dim mono glyphs + two-line mono clock | Superset |
| search entry | in-bar `⌕ search apps · files · ai` with `Alt S` orange kbd chip | ddoemonn palette |
| search panel | 780px center-bottom palette, `>` prompt + block caret, LAUNCH/FILES sections | ddoemonn palette |
| AI assistant surface | dashed orange strip `ask:ollama/llama3.1 — type ? first` | Superset terminal scenes |

## Motion & animation
| Moment | Behavior | Reference |
|---|---|---|
| app launch | palette springs up once (Aurora DNA), contents instant | ddoemonn video |
| icon hover | background wash only, no magnification — console restraint | Superset |
| search open/close | block caret blink steps(1); esc instant | Terminal Noir lock |

## States to screenshot
- [x] `output/screenshots/aurora-console-taskbar.png` ✅
- [x] `output/screenshots/aurora-console-search.png` ✅

## Rust render feasibility note
Cheapest of the Aurora family — opaque surfaces mean no backdrop-filter cost on the UI itself; the colorful canvas is just the desktop wallpaper (outside our window except the bar silhouette). Bundle JetBrains Mono (OFL).
