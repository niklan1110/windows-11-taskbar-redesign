---
concept: aurora-halo
title: Aurora Halo (hybrid: Aurora × Distorted Glass)
status: draft
parent: aurora-glass
references:
  - stages/02_design/output/concepts/concept-aurora-glass.md  (base direction)
  - https://21st.dev/@cult-ui/components/distorted-glass
  - https://pryzm.design (Refero style: Pryzm — luminous specimens in darkness)
axes:
  layout: identical floating pill + slab, but surfaces get liquid-displaced wavy edges
  typography: unchanged Segoe-style humanist (Aurora voice) — the edges are the statement
  color: Aurora midnight + violet, pushed: active apps carry a full glow halo ring
  motion: displacement noise seed animates slowly (liquid idle); hover halo brightens
  material: SVG feTurbulence+feDisplacementMap on the backdrop pseudo-layer — glass that looks wet
feasibility: medium — feDisplacement on backdrop-filter layer works in WebView2 (Blink); cost: one extra filter pass; static seed in v1, animate on hover only
---
# Aurora Halo — design concept (hybrid)

## The idea in three sentences
Aurora taken to its material extreme: the bar and search slab stop being clean rectangles and become *wet glass* — edges displaced by fractal noise (cult-ui Distorted Glass) so the acrylic ripples like a lake surface. Running apps wear violet halo rings instead of dot indicators, one bold Pryzm-style glow per live window. It's the most distinctive of all eight directions — the one a screenshot sells by itself.

## Anatomy
| Element | Treatment | Reference |
|---|---|---|
| taskbar bar | transparent bar over ::before backdrop layer blurred + displaced (feTurbulence 0.006×0.015, scale 14), 1px inner rim light | Distorted Glass (cult-ui) |
| tray / clock | Aurora's dim cluster, unchanged — order against the liquid | Aurora base |
| search entry | pill with violet rim on focus | Aurora base |
| search panel | same liquid-edge slab; content stays crisp (only the surface layer is displaced) | Distorted Glass |
| AI assistant surface | teal-bordered card, unchanged — legibility first | Aurora base |

## Motion & animation
| Moment | Behavior | Reference |
|---|---|---|
| app launch | panel un-blurs as it rises (Aurora DNA); liquid seed holds static for calm | Aurora base |
| icon hover | halo ring brightens 0.5→0.9 alpha + glow radius 24→32px | Pryzm glow specimens |
| search open/close | displacement scale eases 0→14 over 200ms on open — the glass "melts" into place | Distorted Glass video |

## States to screenshot
- [x] `output/screenshots/aurora-halo-taskbar.png` ✅
- [x] `output/screenshots/aurora-halo-search.png` ✅

## Rust render feasibility note
The one risky effect in the family: SVG displacement on a backdrop-filtered layer is Blink-supported but costs a filter pass per frame. Mitigations: static seed (idle = zero GPU delta), cap to bar+panel only, degrade to plain Aurora blur under battery saver or on <1.0 GPU budgets. Fallback design already exists (aurora-glass).
