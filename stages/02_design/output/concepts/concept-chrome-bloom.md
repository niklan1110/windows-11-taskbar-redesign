---
concept: chrome-bloom
title: Chrome Bloom
status: chosen   # owner pick, round 3 — refinement: app tiles keep original brand colors
references:
  - https://21st.dev/component/emiralbayrak038/components/command-palette
  - https://refero.design/s/jetbrains (black-stage industrial craft, single warm accent)
  - https://refero.design/s/superset (restraint on dark)
axes:
  layout: centered pill but as a machined object — brushed-metal bar with inset dark slots, no transparency at all (the anti-glass of round 3)
  typography: Inter 400/500/600 with the clock at 600 — the only concept where the chrome itself is typographic contrast
  color: polished silver multi-stop metal + graphite, one warm accent amber #ea580c (heat against cold metal); app tiles keep their ORIGINAL brand colors (owner refinement)
  motion: anisotropic sheen sweep across the metal, tiles press into their slots (inset shadow deepens), amber heats up on focus
  material: polished chrome — 6-stop metallic gradient, brushed micro-line texture, hairline bevels, iridescent corner bloom
feasibility: strongest — gradients and shadows only, no backdrop-filter at all; renders identically everywhere
---
# Chrome Bloom — design concept

## The idea in three sentences
Round 3 explored glass from every angle — Chrome Bloom is the deliberate opposite: a bar machined from polished steel, sitting opaque on a graphite desk with a warm amber glow rising from underneath like a forge. It steals JetBrains' black-stage industrial craft and the command-palette density of emiralbayrak038's palette, then commits to metal as the material: a six-stop specular gradient, a brushed micro-texture, hairline bevels top and bottom, and a faint iridescent bloom in one corner where light "breaks" like on a heatsink. For a taskbar this answers a different user than the glass concepts — the one who wants the bar to feel like *hardware bolted to the screen*, a control rail, not a window.

## Anatomy
| Element | Treatment | Reference |
|---|---|---|
| taskbar bar | 72px centered pill, radius 22px; metal = 6-stop vertical gradient (#f2f5f8→#d9e0e7→#aeb8c2→#cfd7de→#eef2f6→#9aa5b0) + repeating 1px brushed lines + inset white bevel top / dark bevel bottom; app tiles keep their ORIGINAL brand colors (Excel green, Chrome multicolor, Explorer yellow, …) seated in steel slots with inset bevels; running = amber bar + 8px bloom beneath the tile | jetbrains |
| tray / clock | graphite glyphs on the metal (inverted contrast — dark ink on chrome), clock 600-weight tabular | jetbrains |
| search entry | dark inset slot on the chrome with `Alt S` kbd chip; opens into a dark brushed slab (the metal flips inside-out: outside chrome, inside graphite) | command-palette |
| search panel | 790px graphite slab, brushed texture, 18% white bevel; query = near-black input with amber ring + 4px tint; selected row = 10% amber wash + amber inset ring | command-palette |
| AI assistant surface | 4% white card with amber "Ask AI" title — heat = intelligence, consistent with the running-dot language | jetbrains |

## Motion & animation
| Moment | Behavior | Reference |
|---|---|---|
| app launch | tile presses 1px *into* its slot (inset shadow deepens) over 120ms, then the amber running bar strikes in over 200ms with an 8px bloom | jetbrains |
| icon hover | a specular sheen line sweeps the tile left→right over 300ms ease-out (the anisotropic reflection), glyph brightens 83%→100% | superset |
| search open/close | panel rises 16px over 320ms emphasized; the sheen sweeps once across the whole bar on open (300ms) — you can feel the machine engage | command-palette |

## States to screenshot
- [x] `output/screenshots/chrome-bloom-taskbar.png` — bar at 1920x1080, idle
- [x] `output/screenshots/chrome-bloom-search.png` — search panel open with results

## Rust render feasibility note
The cheapest concept to ship: zero `backdrop-filter`, zero SVG filters — the entire look is multi-stop `linear-gradient`, `repeating-linear-gradient` texture, and `box-shadow` bevels, which rasterize identically in WebView2, native Windows DWM, or even a non-Web renderer later. Amber accent meets 4.5:1 on graphite by construction. The only watch-item is the iridescent `conic-gradient` corner bloom — decorative, safe to drop on low-end builds without touching the identity.
