---
concept: macaron-pop
title: Macaron Pop
status: draft
references:
  - https://21st.dev/@luv-jeri_c92deb60/components/dock
  - https://21st.dev/@ssychui/components/macos-dock
  - https://21st.dev/@preetsuthar17/components/animated-dock
  - https://saybriefly.com (Refero style: SayBriefly — pencil trails and relief)
  - https://tapbots.com (Refero style: Tapbots — toys with a purpose)
axes:
  layout: floating shelf dock with squircle icons, separate white search pill, mini tray tiles
  typography: Bricolage Grotesque display headlines, Nunito rounded UI, heavy 700–900 weights
  color: pastel macaron set (pink/blue/green/lemon/lavender) on lavender-periwinkle sky, ink purple text
  motion: jelly spring overshoot (cubic-bezier(.34,1.8,.64,1)), hover lift+scale with tooltip label, badge pop
  material: white glass shelf with inset white highlight, candy squircles with inner-bottom shade (relief)
feasibility: high — CSS transitions with overshoot curves; relief via inset shadows; no blur beyond the shelf
---
# Macaron Pop — design concept

## The idea in three sentences
The taskbar as a friendly desk toy: a white glass shelf carrying candy-squircle app icons lifted from 000h's Dock and ssychui's magnifying macOS Dock, with Tapbots' toy-fulfillment polish and SayBriefly's Bricolage display voice. Every interaction overshoots slightly and settles — icons lift with a name tag, the AI strip is a pink-to-blue candy bar. It's the anti-Windows: software allowed to be delightful.

## Anatomy
| Element | Treatment | Reference |
|---|---|---|
| taskbar bar | floating shelf, 30px radius, rgba white .72 + 30px blur, inset white top highlight, drop shadow purple .22 | Dock (000h/luv-jeri), macOS Dock (ssychui) |
| tray / clock | three mini rounded tiles (wifi/battery/time) docked at shelf end as second-class citizens | Dock (000h) rail variant |
| search entry | separate white pill with magnifier inside the shelf, hairline purple border | Animated Dock (HextaUI) |
| search panel | 720px rounded sheet above the shelf, filter chips (All/Apps/Files/AI), 2×2 result tiles with squircle icons | Dock glass variant |
| AI assistant surface | pink→lavender→blue candy gradient strip, "ask ↵" white pill button | SayBriefly lemon/aqua stages |

## Motion & animation
| Moment | Behavior | Reference |
|---|---|---|
| app launch | sheet springs up from the shelf with overshoot, tiles pop in staggered 40ms, selected tile stays scaled 1.02 | macOS Dock (ssychui) video |
| icon hover | lift −10px + scale 1.18 with 1.8-bezier jelly, name tag fades above, running dots under icons | Animated Dock (HextaUI) |
| search open/close | shelf icons keep magnification state as sheet opens; badge counts pop-scale on arrival | macOS Dock badges |

## States to screenshot
- [x] `output/screenshots/macaron-pop-taskbar.png` — bar at 1920x1080, idle (one icon lifted with label) ✅
- [x] `output/screenshots/macaron-pop-search.png` — search sheet open with results ✅

## Rust render feasibility note
Spring overshoot via CSS cubic-bezier — free. Relief squircles = stacked inset shadows, no filters. Risk: Bricolage Grotesque is large; subset to used glyphs and bundle (OFL). Everything survives mid-tier GPUs.
