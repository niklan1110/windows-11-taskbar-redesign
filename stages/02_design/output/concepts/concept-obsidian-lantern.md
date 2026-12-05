---
concept: obsidian-lantern
title: Obsidian Lantern
status: draft
references:
  - https://21st.dev/component/jatin-yadav05/components/animated-ai-chat
  - https://refero.design/s/superset (single accent lit on near-black)
  - https://refero.design/s/pryzm (glass specimens in darkness)
axes:
  layout: centered pill but content-LED — tiles are recessed slots in a single smoked slab, no per-tile plates
  typography: Inter 400/500/600, warm off-white #e9f0f2 on a purpose-built dark neutral scale (never #000/#fff)
  color: one bioluminescent accent, teal #2dd4bf (deep #0d9488), used only for active / focus / running — device-premium
  motion: light travels — glow bleeds under the bar on wake, running dots pulse once on launch, focus ring blooms
  material: dark smoked glass lit from within — 34px smoke blur, inner lantern glow along the bottom edge, caustic streaks
feasibility: strong — glow is box-shadow/gradients only; safe in WebView2
---
# Obsidian Lantern — design concept

## The idea in three sentences
A slab of smoked obsidian glass with a lamp behind it: the UI is dark and quiet, and light only appears where the machine is *active* — a running app, a focused field, an AI answer. It steals Superset's discipline of a single accent on a near-black stage and Pryzm's specimens-floating-in-darkness mood, then adds the one memorable element: a refracted light line that runs along the bottom lip of every glass surface and bleeds onto the desktop. For a taskbar — an object that lives at the edge of the screen all day — the lantern metaphor gives it presence without noise: at rest it nearly disappears, in use it glows.

## Anatomy
| Element | Treatment | Reference |
|---|---|---|
| taskbar bar | 74px centered pill, radius 26px; smoked gradient (`rgba(27,38,43,.86)→rgba(17,24,28,.92)`) + `blur(34px) saturate(1.25)`; lantern line: 2px teal gradient + 26px bloom under the bottom edge; tiles are recessed slots (`--surface-2` + hairline) that light teal when running | superset |
| tray / clock | slate glyphs at 44% white, clock in full text-1, teal battery fill | pryzm |
| search entry | recessed capsule with `Alt S` kbd chip; opens into the panel with the query field igniting (teal border + 34px outer bloom) | superset |
| search panel | same smoke slab, 790px; query = teal-ringed input with `0 0 34px` glow; selected row = 8% teal wash + teal inset ring | animated-ai-chat |
| AI assistant surface | the brightest lit card in the UI (5% teal fill, 24% teal border, teal title) — light = intelligence, consistently | superset |

## Motion & animation
| Moment | Behavior | Reference |
|---|---|---|
| app launch | running dot ignites: opacity 0→1 + 8px bloom over 200ms ease-out, tile border animates to teal over 320ms | superset |
| icon hover | slot's inner top edge brightens (inset highlight 8%→14%) over 120ms — the lantern behind that tile turns up, nothing moves | pryzm |
| search open/close | panel rises 16px + fades over 320ms emphasized; the bottom lantern line draws from center outward (scaleX 0→1) in 320ms — the object "switches on" | animated-ai-chat |

## States to screenshot
- [x] `output/screenshots/obsidian-lantern-taskbar.png` — bar at 1920x1080, idle
- [x] `output/screenshots/obsidian-lantern-search.png` — search panel open with results

## Rust render feasibility note
All glow is `box-shadow` + linear-gradient on composited layers — no SVG filters, safe at 60fps in WebView2. Dark neutral scale (#0c1114 base, #e9f0f2 text) keeps contrast ≥4.5:1 for secondary text by construction. The one caution: `backdrop-filter: blur(34px)` over *bright* wallpapers (this concept assumes dark scenes) can wash out; ship a per-wallpaper luminance check in settings and let the smoke alpha rise to .95 in bright environments — the fallback is a near-opaque slab, which still holds the design.
