---
concept: aurora-glass
title: Aurora Glass
status: draft
references:
  - https://21st.dev/@aashirzayd/components/desktop-os
  - https://21st.dev/@jatin-yadav05/components/animated-ai-chat
  - https://21st.dev/@cult-ui/components/distorted-glass
  - https://21st.dev/r/.../mac-style-floating-dock (Mac-Style Floating Dock, id 43047)
  - https://meltkit.com (Refero style: MeltKit — Color under glass)
  - https://pryzm.design (Refero style: Pryzm — luminous specimens in darkness)
axes:
  layout: centered floating pill bar, search pill inline at left of pins
  typography: Segoe-Variable humanist sans, generous 15–19px, uppercase micro-labels
  color: deep navy canvas, violet/teal/pink aurora gradients used only for active/glow states
  motion: fisheye icon magnification, spring panel entry with scale+blur unsharp, glow pulse on active app
  material: heavy acrylic — 46–60px backdrop blur + saturation boost + film grain + inner top highlight
feasibility: high in Tauri/WebView2 — backdrop-filter blur is native-fast on Windows; grain via SVG filter; spring = CSS transition with cubic-bezier overshoot
---
# Aurora Glass — design concept

## The idea in three sentences
The Windows 11 bar you wished Microsoft shipped: a floating acrylic pill hovering over an aurora-lit desktop, borrowing Desktop OS's centered shell layout and MeltKit's "color under glass" discipline where gradient appears only when something is alive (active app, focused search). Search opens as one big frosted slab that blurs everything behind it into privacy, à la Distorted Glass. It feels premium-calm at rest and electric when touched.

## Anatomy
| Element | Treatment | Reference |
|---|---|---|
| taskbar bar | 64px floating pill, 22px radius, rgba navy .52 + 46px blur + saturate 1.7, 1px white .14 stroke, inset top highlight | Desktop OS (aashirzayd) |
| tray / clock | dim glyph cluster + right-aligned two-line clock, separated by hairline | Desktop OS (aashirzayd) |
| search entry | inline pill inside the bar with 🔍 + placeholder + `Alt S` kbd chip; focus = violet ring + outer glow | Mac-Style Floating Dock |
| search panel | 760px slab, 60px blur, APPS/FILES uppercase micro-headers, selected row = violet→teal gradient wash | Animated AI Chat (jatin-yadav05) |
| AI assistant surface | bordered teal card inside results, gradient tint, provider + model named in the title line | Animated AI Chat (jatin-yadav05) |

## Motion & animation
| Moment | Behavior | Reference |
|---|---|---|
| app launch | panel scales 0.96→1 + blur 12px→0, 240ms spring (cubic-bezier(.34,1.4,.64,1)) | MeltKit product scenes |
| icon hover | 46→56px neighborhood magnification (fisheye), dot indicator stretches | Mac-Style Floating Dock |
| search open/close | panel rises 24px with spring; result rows stagger-fade 30ms apart; caret blink in query | Animated AI Chat |

## States to screenshot
- [x] `output/screenshots/aurora-glass-taskbar.png` — bar at 1920x1080, idle ✅
- [x] `output/screenshots/aurora-glass-search.png` — search panel open with results ✅

## Rust render feasibility note
All effects map to WebView2-native CSS (backdrop-filter, filter:blur, box-shadow glow). Risk: heavy blur over video content costs GPU; fallback = flat navy 92% opacity when battery-saver. Spring curves are pure CSS — survives any Tauri version.
