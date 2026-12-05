---
concept: {slug}
title: {Concept title}
status: draft   # draft | reviewed | chosen | rejected
references:    # concrete UI references this concept stands on
  - {21st.dev url or component id}
  - {Refero screen/style url}
axes:          # at least 3 axes this concept differs on from the other three
  layout: {one line}
  typography: {one line}
  color: {one line}
  motion: {one line}
  material: {one line}
feasibility: {one line — how well this survives Rust rendering in the likely frameworks}
---
# {Concept title} — design concept

## The idea in three sentences
{What it feels like, what it steals from which reference, why it fits a taskbar.}

## Anatomy
| Element | Treatment | Reference |
|---|---|---|
| taskbar bar | {height, alignment, background/blur, icon style} | {url} |
| tray / clock | {treatment} | {url} |
| search entry | {where it lives, how it opens} | {url} |
| search panel | {layout of apps/files/AI results} | {url} |
| AI assistant surface | {how the assistant presents itself} | {url} |

## Motion & animation
| Moment | Behavior | Reference |
|---|---|---|
| app launch | {…} | {url} |
| icon hover | {…} | {url} |
| search open/close | {…} | {url} |

## States to screenshot
- [ ] `output/screenshots/{slug}-taskbar.png` — bar at 1920x1080, idle
- [ ] `output/screenshots/{slug}-search.png` — search panel open with results

## Rust render feasibility note
{Which effects risk the chosen 03 framework (e.g. heavy blur, spring physics), and the fallback.}
