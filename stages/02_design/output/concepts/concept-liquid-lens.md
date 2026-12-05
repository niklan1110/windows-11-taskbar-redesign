---
concept: liquid-lens
title: Refract (Liquid Lens)
status: draft
references:
  - https://21st.dev/component/cult-ui/components/distorted-glass
  - https://21st.dev/component/aashirzayd/components/desktop-os
  - https://refero.design/s/Pryzm (glass specimens floating in darkness)
axes:
  layout: centered floating pill, but the panel is the same lens material as the bar — one continuous glass language
  typography: Inter 400/500/600 only; light IS the hierarchy (rim-light + text-shadow carry emphasis)
  color: no brand accent — light refraction is the effect; teal reserved strictly as the semantic "AI" color
  motion: morphing pill → panel (shared-element), specular highlight sweeps on hover, refraction scale animates on open
  material: near-clear water lens — 3px blur + saturate(2) + SVG feDisplacementMap refraction + specular rim gradients
feasibility: strong — backdrop-filter blur/saturate is native in Tauri's WebView2; feDisplacementMap is the one risk (see note)
---
# Refract (Liquid Lens) — design concept

## The idea in three sentences
The bar is a drop of clear water lying on the desktop: content behind it stays almost fully visible, bends slightly at the edges, and catches a bright specular rim along its top lip. It steals the displacement-refraction trick from 21st.dev's Distorted Glass and the floating-pill anatomy from desktop-os, then removes almost every color decision — the wallpaper is the palette, light is the accent. For a taskbar this is the honest answer to "redesign the Windows 11 bar": Windows 11 already wants translucency; Refract takes it to its physical conclusion instead of painting frosted plastic over it.

## Anatomy
| Element | Treatment | Reference |
|---|---|---|
| taskbar bar | 74px centered pill, radius 37px; near-clear glass: `backdrop-filter: blur(3px) saturate(2.0) brightness(1.07)` + `feDisplacementMap` refraction at the edges; inset rim-light top / rim-shadow bottom; app tiles are saturated gradient squares with SVG glyphs | distorted-glass |
| tray / clock | white glyphs at 85% opacity, tabular-nums clock, no plate — glyphs sit directly on the lens | desktop-os |
| search entry | pill inside the bar (`Search apps, files, AI… ` + `Alt S` kbd chip); opens by morphing into the panel (shared-element transition) | desktop-os |
| search panel | same lens material, 780px, query field is a brighter lens capsule; groups APPS / FILES with gradient tiles + SVG icons, selected row = white 16% wash + inset rim | distorted-glass |
| AI assistant surface | one teal-bordered band (`rgba(45,212,191,.3)`) — the only chromatic element in the entire UI, which is what makes it read as "the smart part" | Pryzm |

## Motion & animation
| Moment | Behavior | Reference |
|---|---|---|
| app launch | tile squishes to 0.94 for `--duration-fast` (120ms, ease-out), running dot fades in with a 6px white bloom | desktop-os |
| icon hover | specular sweep (the `::after` gradient) translates across the tile over 200ms ease-out; tile lifts 2px | distorted-glass |
| search open/close | query pill morphs into the panel over `--duration-slow` (320ms, emphasized easing); refraction `scale` animates 16→0 during the morph so the glass "settles" | distorted-glass |

## States to screenshot
- [x] `output/screenshots/liquid-lens-taskbar.png` — bar at 1920x1080, idle
- [x] `output/screenshots/liquid-lens-search.png` — search panel open with results

## Rust render feasibility note
Tauri (WebView2 on Windows) renders `backdrop-filter: blur+saturate` natively and cheaply; this concept's core look is safe. The `feDisplacementMap` edge refraction is the one risk: SVG filters on a backdrop layer can drop to 30fps on low-end GPUs. Fallback ladder: (1) keep displacement only on the panel (larger, slower to appear), bar keeps plain blur+rim; (2) fake refraction with a doubled inset border + slight `scale` on a duplicated wallpaper layer — 60fps guaranteed. Teal AI band and gradient tiles are plain CSS, zero risk.
