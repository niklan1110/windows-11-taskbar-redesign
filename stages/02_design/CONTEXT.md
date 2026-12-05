# 02_design - four concepts with screenshots

One job: deliver 4 meaningfully different, reference-grounded taskbar design concepts with screenshots for the owner to choose from.

## Inputs
- Working (this run): `../01_research/output/spec.md`, `../01_research/output/gap-research.md`
- Reference (every run): `../../_shared/constraints.md`
- Example (optional): `examples/` (a concept file + screenshot from a past run worth matching)

Do NOT load: `../01_research/` notes beyond its two outputs, `../03_architecture/`, the whole `_shared/` folder.

## Process
1. If an input is missing or empty, stop and say which. `output/check.md` of stage 01 must say `pass`.
2. Research first, per concept: pull UI references from 21st.dev (component/section search: taskbars, command palettes, dock/launcher UIs, search overlays, animations) and Refero (screen and style searches). Each concept names the concrete references it stands on — no reference, no concept.
3. Copy `_templates/design-concept.md` once per concept into `output/concepts/concept-{slug}.md`. The 4 concepts must differ on at least three axes each (layout, typography, color system, motion/animation, depth/material, iconography, search entry pattern). Four recolors of one layout = fail.
4. Build each concept as a static HTML prototype at real taskbar proportions (1920x1080 canvas, taskbar + opened search panel state) and capture a screenshot into `output/screenshots/`.
5. State per concept: animation behavior described in the concept file (entry, hover, search-open), and a rough Rust-render feasibility note (can the chosen effects survive the likely 03 framework candidates?).

## Outputs
- `concepts/concept-{slug}.md` x4 (from `_templates/design-concept.md`) -> `output/concepts/`
- `{slug}-taskbar.png`, `{slug}-search.png` -> `output/screenshots/`
- `concepts-index.md` (one table: concept, axes, references, screenshots) -> `output/`

## Check
A person (the owner) views the screenshots side by side and either picks a concept or orders revisions; approval also requires the 4 concepts to look genuinely distinct at a glance. The agent records the verdict in `output/check.md` (first line `pass` or `fail: <why>`); `pass` must name the chosen concept slug.
