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

## Liquid transparency round 3 (owner asked: "take the liquid glass and transparency ideas and explore completely new directions")

New material theses, not re-skins of rounds 1–2: each concept is built from one physical material (water lens / acrylic stack / smoked obsidian / polished chrome) with its own neutral scale, researched accent, SVG icon set, and motion language. All four ship SVG icons only (no emoji) and a believable desktop scene so the material has something to sit on.

| Concept | Material thesis | Theme | Accent (research reason) | Memorable element | Key references |
|---|---|---|---|---|---|
| [Refract](concepts/concept-liquid-lens.md) | near-clear water lens: refraction at edges, specular rim, content crisp | dark | none — light is the effect; teal = semantic AI only | morphing pill→panel with refraction "settle" | 21st: distorted-glass, desktop-os · Refero: Pryzm |
| [Frost Depth](concepts/concept-frost-depth.md) | thick frosted acrylic sheets in parallax stack (deep plate + crisp front plate) | light | blue #2563eb (trust; Windows-adjacent, not indigo) | two sheets enter with 24px parallax offset | 21st: distorted-glass, animated-ai-chat · Refero: Minimalissimo |
| [Obsidian Lantern](concepts/concept-obsidian-lantern.md) | dark smoked glass lit from within; light only where the machine is active | dark | teal #2dd4bf (device-premium, Superset/Pryzm lineage) | lantern light-line bleeds from under every glass surface | 21st: animated-ai-chat · Refero: Superset, Pryzm |
| [Chrome Bloom](concepts/concept-chrome-bloom.md) | machined polished steel with original-color brand app icons — the deliberate anti-glass of the round | dark | amber #ea580c (heat against cold metal) | anisotropic sheen sweeps the bar on open | 21st: command-palette (emiralbayrak038) · Refero: JetBrains, Superset |

Distinctness check (contract rule "four recolors = fail"): material differs on all four (clear refraction / stacked acrylic / smoked glow / opaque metal); theme splits 3 dark + 1 light; accents are four different hues each with a stated reason, none indigo/violet; the memorable element differs per concept (refraction settle / parallax sheets / lantern line / sheen sweep); and Chrome Bloom shares no transparency DNA with the other three.

Round-3 pick: owner views `screenshots/{liquid-lens,frost-depth,obsidian-lantern,chrome-bloom}-{taskbar,search}.png` and picks a slug — recorded in `check.md` naming the chosen concept.

