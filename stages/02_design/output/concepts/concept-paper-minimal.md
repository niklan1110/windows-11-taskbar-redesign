---
concept: paper-minimal
title: Paper Minimal
status: draft
references:
  - https://21st.dev/@ddoemonn/components/command-palette
  - https://21st.dev/@emiralbayrak038/components/command-palette
  - https://21st.dev/@preetsuthar17/components/animated-dock
  - https://minimalissimo.com (Refero style: Minimalissimo — objects before rhetoric)
axes:
  layout: 54px hairline white full-width bar, centered top search card, dot-grid desktop
  typography: Inter 450 weight, 11px tracked uppercase section labels, text-wrap balance
  color: pure white canvas, black ink only, single green "local-first" dot — zero decorative color
  motion: 120ms fades only, no transforms, card appears already-formed (respect for attention)
  material: paper — flat fills, 1px #e7e7ea hairlines, whisper shadow (0 24 70 rgba .13)
feasibility: highest — flat paper surfaces, one variable font, hairline borders; indistinguishable from native at a glance
---
# Paper Minimal — design concept

## The idea in three sentences
A taskbar that respects attention: a 54px white hairline bar where the only solids are HextaUI-style black circles marking start and running apps, and search is a center-top paper card in ddoemonn's command-palette grammar — sections, kbd chips, one black + tile. Minimalissimo's "objects before rhetoric" governs everything: no gradients, no blur theatre, no color except the green `● local-first · no web results` promise in the footer. It is the visual proof that this product has nothing to sell you.

## Anatomy
| Element | Treatment | Reference |
|---|---|---|
| taskbar bar | 54px full-width, rgba white .92 + 18px blur, 1px top hairline; black-circle start tile + round running indicators | Animated Dock (HextaUI black-circle trick) |
| tray / clock | bare gray glyphs + status dot, no containers | Minimalissimo |
| search entry | bordered pill in-bar `⌕ Search apps and files` + `⌘K` chip | emiralbayrak038 palette |
| search panel | 680px top-center card, 16px radius, hairline border, SUGGESTED/FILES labels, kbd chips right-aligned | ddoemonn command-palette |
| AI assistant surface | single hairline row "Ask AI · Ollama — llama3.1", no box decoration | Minimalissimo restraint |

## Motion & animation
| Moment | Behavior | Reference |
|---|---|---|
| app launch | card fades in 120ms, fully formed — no scale, no slide | ddoemonn palette (fast, no bounce) |
| icon hover | background wash #f5f5f6 only, 80ms | HextaUI minimal hover |
| search open/close | rows never animate individually — instant read; selection is a flat #f0f0f1 wash, no border glow | Minimalissimo editorial calm |

## States to screenshot
- [x] `output/screenshots/paper-minimal-taskbar.png` — bar at 1920x1080, idle ✅
- [x] `output/screenshots/paper-minimal-search.png` — search card open with results ✅

## Rust render feasibility note
The safest render target: flat colors and hairlines are GPU-trivial and pixel-identical across WebView2 versions. Only risk is looking "too plain" next to Windows' own acrylic — mitigated by the dot-grid desktop and precise 450-weight type.
