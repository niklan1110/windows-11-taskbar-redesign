# Concepts index — stage 02 (four directions, one table)

Each concept must differ on ≥3 axes; rows are the axes. Screenshots: `screenshots/{slug}-{state}.png` at 1920×1080.

| Concept | Layout | Type | Color | Motion | Material | Key references |
|---|---|---|---|---|---|---|
| [Aurora Glass](concepts/concept-aurora-glass.md) | centered floating pill | Segoe-style humanist | navy + aurora violet/teal/pink | fisheye magnify, spring + blur-unsharp | 46–60px acrylic blur, grain | 21st: desktop-os, animated-ai-chat, distorted-glass, mac-style-floating-dock · Refero: MeltKit, Pryzm |
| [Terminal Noir](concepts/concept-terminal-noir.md) | full-width solid slab, left-aligned | JetBrains Mono | #0d0d10 + single burnt orange | instant snap, 20ms stagger, block caret | matte flats, hairlines, CRT scanlines | 21st: command-palette (ddoemonn), animated-ai-chat · Refero: Superset, JetBrains |
| [Macaron Pop](concepts/concept-macaron-pop.md) | shelf dock + squircles + mini tiles | Bricolage Grotesque / Nunito heavy | pastel macaron on lavender sky | jelly overshoot, lift+tag, badge pop | white glass shelf, candy relief squircles | 21st: dock (000h), macos-dock (ssychui), animated-dock · Refero: SayBriefly, Tapbots |
| [Paper Minimal](concepts/concept-paper-minimal.md) | 54px hairline bar + top-center card | Inter 450 | white/black, one green status dot | 120ms fades only | paper flats, 1px hairlines, whisper shadow | 21st: command-palette ×2, animated-dock · Refero: Minimalissimo |

Distinctness check (contract rule "four recolors = fail"): layout differs on all four (floating pill / solid slab / shelf-dock / hairline bar), typography differs on all four (humanist / mono / display grotesque / neutral 450), motion differs on all four (spring+fisheye / instant / jelly overshoot / fade-only), material differs (heavy blur / matte+scanline / white glass+relief / flat paper).

Check gate: owner views `screenshots/` side by side and picks a slug — recorded in `check.md` naming the chosen concept.

## Aurora hybrid round 2 (owner asked: "Aurora is nice — give me hybrids")

All four keep the Aurora floating-pill + bottom-slab architecture; the second name supplies the infused direction.

| Concept | Fuses | Delta from Aurora Glass | Key added references |
|---|---|---|---|
| [Aurora Console](concepts/concept-aurora-console.md) | × Terminal Noir | opaque matte-black UI, JetBrains Mono, burnt orange, command-palette search | ddoemonn palette · Superset |
| [Aurora Soft](concepts/concept-aurora-soft.md) | × Macaron Pop | white glass on pastel dawn sky, Nunito rounded, candy indicator + jelly springs | Dock (000h) · SayBriefly |
| [Aurora Morning](concepts/concept-aurora-morning.md) | × Paper Minimal | daylight acrylic, hairlines, Inter 450, single violet accent, muted motion | ddoemonn palette · Minimalissimo |
| [Aurora Halo](concepts/concept-aurora-halo.md) | × Distorted Glass | liquid displaced glass edges + violet halo rings on running apps | cult-ui Distorted Glass · Pryzm |

