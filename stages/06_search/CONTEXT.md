# 06_search — apps + files + calc pipeline and search panel

One job: deliver F3 — the search soul: instant, local-first, keyboard-complete.

## Inputs
- Working (this run): `../05_shell_scaffold/output/shell-report.md`, `app/`
- Reference (every run): `../../_shared/constraints.md`, `../03_architecture/output/architecture.md` (§3.2)

## Process
1. If `../05_shell_scaffold/output/check.md` is not `pass`, stop and say so.
2. `core-search`: Start-menu/UWP app enumeration, Windows Search API via COM `CSearchQueryHelper` (with startup probe + graceful degrade), `nucleo` fuzzy ranking with recency/frequency in `redb`, inline calculator/unit conversion, web results only behind explicit opt-in (default off).
3. Search panel UI per Chrome Bloom: query field, APPS/FILES sections, AI band, kbd chips; arrows/Enter/Ctrl+Enter (admin); hotkey open/close from the bar.
4. Enforce budgets from spec F8: local results <150 ms perceived (apps stream first); document measurements.

## Outputs
- `app/` changes + `output/search-report.md` (incl. latency measurements)

## Check
fmt/clippy/build exit 0 + demo: hotkey opens panel, "report" returns pinned app + file with citations of path, calculator evaluates, results fully keyboard-navigable. Owner confirms; agent records `output/check.md`.
