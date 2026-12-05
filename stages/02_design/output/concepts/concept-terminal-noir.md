---
concept: terminal-noir
title: Terminal Noir
status: draft
references:
  - https://21st.dev/@ddoemonn/components/command-palette
  - https://21st.dev/@jatin-yadav05/components/animated-ai-chat
  - https://superset.sh (Refero style: Superset — terminals with stage lighting)
  - https://jetbrains.com (Refero style: JetBrains — sculptural software confidence)
axes:
  layout: full-width solid slab, left-aligned monospace chips, prompt-style search inline
  typography: JetBrains Mono everywhere, 13.5px UI, uppercase 11px section labels with 0.2em tracking
  color: #0d0d10 solid black surfaces, single burnt-orange accent (#e8804a), green status only
  motion: no bounce — instant snap-open, row stagger 20ms, block caret blink, scanline texture
  material: zero blur, 1px hairline borders, matte panels, faint CRT scanline overlay on content
feasibility: highest of all four — flat solid surfaces, mono font, no blur; runs on weakest GPUs
---
# Terminal Noir — design concept

## The idea in three sentences
The taskbar as a trustworthy console: a full-width matte-black slab with JetBrains Mono chips, a `>` prompt where search lives, and Superset's burnt-orange mono labels as the only color in the room. The palette is a real command palette (ddoemonn's fuzzy-highlight structure), keyboard-first to the bone — "⏎ no mouse required" is printed in the footer. It tells the power user: this bar is a tool, not a toy, and it never shows you an ad.

## Anatomy
| Element | Treatment | Reference |
|---|---|---|
| taskbar bar | 56px full-width solid #0d0d10, 1px top hairline, left-aligned `start` + prompt + app chips with 8px square status dots | Superset (mono labels on black) |
| tray / clock | right cluster: `⌥S palette` / `CPU 4%` mono stat chips, glyph tray, mono clock | Superset |
| search entry | inline `>` prompt field with blinking block caret, min 340px, hairline border | ddoemonn command-palette |
| search panel | 780px center-top palette, LAUNCH/FILES sections, fuzzy hits tinted orange, `FUZZY` tag chip | ddoemonn command-palette |
| AI assistant surface | dashed orange-outline strip: `ask:ollama/llama3.1 — type ? first`, reads like a command hint | Superset terminal scenes |

## Motion & animation
| Moment | Behavior | Reference |
|---|---|---|
| app launch | palette appears instantly (0ms open, feels compiled), rows stagger in 20ms | ddoemonn palette video |
| icon hover | chip background only, no scale — zero bounce, 80ms | JetBrains console scenes |
| search open/close | esc = instant vanish; block caret blink 1s steps(1); scanlines give CRT life without animating | Superset |

## States to screenshot
- [x] `output/screenshots/terminal-noir-taskbar.png` — bar at 1920x1080, idle ✅
- [x] `output/screenshots/terminal-noir-search.png` — search panel open with results ✅

## Rust render feasibility note
Cheapest concept by far — solid fills, 1px borders, one webfont. No backdrop-filter at all, safe on remote desktops and battery saver. Mono font must be bundled (OFL license) to avoid layout shift.
