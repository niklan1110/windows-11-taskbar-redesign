---
concept: frost-depth
title: Frost Depth
status: draft
references:
  - https://21st.dev/component/cult-ui/components/distorted-glass
  - https://21st.dev/component/jatin-yadav05/components/animated-ai-chat
  - https://refero.design/s/minimalissimo (neutral daylight compositions)
axes:
  layout: two-plane parallax stack — every surface is a deep plate behind a crisp plate; search panel floats a full layer above the bar
  typography: Inter 400/500/600 on a light theme — the only light concept of round 3
  color: cool ice-blue neutrals + one researched accent, blue #2563eb (trust; Windows-adjacent without being indigo)
  motion: parallax offset between sheets on open, 80px blur "focus pull" (deep sheet sharpens as front sheet settles)
  material: thick frosted acrylic SHEETS — 26–80px blur, opaque white stack, top-only edge light, film grain
feasibility: strong — pure backdrop-filter + borders; no SVG filters, so 60fps in WebView2 is realistic
---
# Frost Depth — design concept

## The idea in three sentences
Instead of one thin pane of glass, Frost Depth stacks *thick acrylic sheets*: a deep frosted plate carries the shadow, a crisper front plate carries the content, and the gap between them is the design. It steals the frosted depth layering from Animated AI Chat and the neutral daylight restraint from Minimalissimo, and it is the round-3 concept that behaves most like a physical object — sheets of acrylic slid over the desktop. For a taskbar, the stack reads as "pinned layer over your work" — exactly the mental model of a bar that sits above windows all day without hiding them.

## Anatomy
| Element | Treatment | Reference |
|---|---|---|
| taskbar bar | 74px centered pill built from two sheets: deep plate (`blur(80px) saturate(1.35)`, offset -10/-14px, 90px drop shadow) + front plate (`blur(26px) saturate(1.6)`, white .62, 1.5px white inset top edge); running app = 16px blue underline bar | animated-ai-chat |
| tray / clock | graphite glyphs (#33404d) on the front sheet, tabular-nums clock, green battery fill | minimalissimo |
| search entry | white capsule with `Alt S` kbd chip; on open it lifts into its own double-sheet panel one layer above the bar | animated-ai-chat |
| search panel | 790px double-sheet stack; query field is a solid white input with blue focus ring (`0 0 0 4px` tint) — the only place the sheet is fully opaque, because that is where you type | minimalissimo |
| AI assistant surface | separate white .66 card inside the sheet, blue "Ask AI" title — a card-in-sheet, keeping the layered metaphor consistent | animated-ai-chat |

## Motion & animation
| Moment | Behavior | Reference |
|---|---|---|
| app launch | front sheet's underline indicator grows from 4px to 16px width over 200ms ease-out; tile dips 1px | animated-ai-chat |
| icon hover | front sheet lifts the tile 2px + shadow deepens over 120ms; deep plate stays (the parallax gap widens) | minimalissimo |
| search open/close | panel's two sheets enter with a 24px parallax offset (deep plate trails front plate by ~60ms), settle over 320ms with emphasized easing | animated-ai-chat |

## States to screenshot
- [x] `output/screenshots/frost-depth-taskbar.png` — bar at 1920x1080, idle
- [x] `output/screenshots/frost-depth-search.png` — search panel open with results

## Rust render feasibility note
The safest concept of round 3: every effect is `backdrop-filter`, border, or box-shadow — all GPU-composited in WebView2 with no SVG filter risk. The double-blur (two stacked `backdrop-filter` layers) is the only cost; on integrated graphics cap the deep plate at `blur(48px)` and drop its saturate. Light theme is also the accessibility-friendly option: text sits at WCAG AAA on the opaque query field, and the sheet stack gives ≥7:1 contrast everywhere else without text-shadows.
