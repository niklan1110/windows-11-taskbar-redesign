---
concept: aurora-morning
title: Aurora Morning (hybrid: Aurora × Paper Minimal)
status: draft
parent: aurora-glass
references:
  - stages/02_design/output/concepts/concept-aurora-glass.md  (base direction)
  - https://21st.dev/@ddoemonn/components/command-palette
  - https://minimalissimo.com (Refero style: Minimalissimo — objects before rhetoric)
axes:
  layout: same floating pill + bottom slab, tightened radii (16px) and thinner strokes
  typography: Inter 450 neutral — Aurora's structure with Paper's voice
  color: daylight canvas #eef1fa washes, pure-white surfaces, single violet #5e4cff accent
  motion: Aurora springs muted to 160ms ease-outs; focus ring glow is the only drama
  material: light acrylic — white .75–.86 blur over a pale dawn gradient, 1px #e7e7ea hairlines
feasibility: highest of the Aurora family — light acrylic is cheap; hairlines render crisply at any DPI
---
# Aurora Morning — design concept (hybrid)

## The idea in three sentences
Aurora Glass after a good night's sleep: the same floating pill and bottom search slab, but flipped to daylight — white acrylic on a pale dawn gradient with Paper Minimal's hairline discipline and Inter 450 calm. Violet survives as the single accent, reserved for focus and selection. It reads as the honest, calm "productivity mode" twin of Aurora — the light theme that isn't an afterthought.

## Anatomy
| Element | Treatment | Reference |
|---|---|---|
| taskbar bar | floating pill, rgba white .75 + blur, 16px radius, 1px #e7e7ea hairline, violet 3px active underline | Aurora base + Paper hairlines |
| tray / clock | neutral gray glyphs, ink clock | Paper Minimal |
| search entry | white pill, gray placeholder, `Alt S` chip on #fcfcfd | ddoemonn palette |
| search panel | white glass slab, APPS/FILES gray micro-labels, selection = #f0f0f1 + violet hairline | ddoemonn palette |
| AI assistant surface | #fcfcfd card, violet title, no gradient | Minimalissimo restraint |

## Motion & animation
| Moment | Behavior | Reference |
|---|---|---|
| app launch | 160ms ease-out rise, no overshoot | Paper calm + Aurora DNA |
| icon hover | #f5f5f6 wash only | Paper Minimal |
| search open/close | violet focus ring glow (0 0 0 4px rgba(94,76,255,.10)) as the signature moment | ddoemonn focus states |

## States to screenshot
- [x] `output/screenshots/aurora-morning-taskbar.png` ✅
- [x] `output/screenshots/aurora-morning-search.png` ✅

## Rust render feasibility note
Light acrylic over a bright canvas is the most GPU-friendly blur variant (no saturation boost). The real risk in light mode is contrast drift — all text tokens pass AA on white (ink #14161f at 14px+).
