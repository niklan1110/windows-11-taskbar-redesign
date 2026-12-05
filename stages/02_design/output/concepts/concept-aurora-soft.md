---
concept: aurora-soft
title: Aurora Soft (hybrid: Aurora × Macaron Pop)
status: draft
parent: aurora-glass
references:
  - stages/02_design/output/concepts/concept-aurora-glass.md  (base direction)
  - https://21st.dev/@luv-jeri_c92deb60/components/dock
  - https://saybriefly.com (Refero style: SayBriefly — pencil trails and relief)
axes:
  layout: same floating pill, widened radius to 26px shelf-like, search pill fully white
  typography: Nunito rounded 700–800 UI weights (Macaron voice) on the acrylic shell
  color: daylight pastel aurora — lavender/sky/pink sky wash, ink-purple text, candy gradient indicator
  motion: jelly overshoot returns (1.8-bezier lift) instead of Aurora's restrained spring
  material: white glass (.66 white + 30px blur) instead of navy acrylic, inset white top highlight
feasibility: high — same CSS toolkit as Aurora; pastel wash costs nothing; Nunito subsetted
---
# Aurora Soft — design concept (hybrid)

## The idea in three sentences
Aurora's floating-shell architecture rendered in Macaron's daylight: the pill becomes white glass on a lavender-sky pastel aurora, the active-app indicator is a pink→violet→sky candy gradient, and the AI card is Macaron's full candy bar. It keeps Aurora's premium blur physics but swaps midnight confidence for friendliness — the taskbar that waves at you.

## Anatomy
| Element | Treatment | Reference |
|---|---|---|
| taskbar bar | floating pill 26px radius, rgba white .66 + 30px blur, inset white highlight, purple drop shadow | Dock (000h) glass variant |
| tray / clock | ink-dim glyphs, heavy-weight clock | Dock (000h) |
| search entry | solid white pill, purple hairline, `Alt S` chip | Macaron search pill |
| search panel | white glass sheet; selected row = lavender→sky gradient wash with violet border | Dock glass + SayBriefly aqua stages |
| AI assistant surface | full pink→lavender→sky candy strip with deep-purple type | Macaron concept |

## Motion & animation
| Moment | Behavior | Reference |
|---|---|---|
| app launch | sheet springs with overshoot (cubic-bezier(.34,1.8,.64,1)) | macOS Dock (ssychui) |
| icon hover | lift −8px + scale 1.12 jelly, name tag | Animated Dock (HextaUI) |
| search open/close | rows stagger-pop 40ms; candy AI strip slides in last | SayBriefly playfulness |

## States to screenshot
- [x] `output/screenshots/aurora-soft-taskbar.png` ✅
- [x] `output/screenshots/aurora-soft-search.png` ✅

## Rust render feasibility note
Identical tech to Aurora (one backdrop-filter tier lighter). Contrast check needed on white glass for accessibility (WCAG AA on ink-purple #2a2440 passes). Nunito is compact; subset + preload.
