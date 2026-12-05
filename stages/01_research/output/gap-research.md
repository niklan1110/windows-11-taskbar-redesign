# Gap research — what users miss/hate in the stock Windows 11 taskbar

Status: draft, awaiting owner check. Themes distilled from Reddit threads, vendor reviews, and tech press, 2021→2026. Each finding carries its source; each theme ends with the opportunity for this app.

## T1. Position & size lock-in
- Taskbar is stuck to the bottom; moving to top/sides was removed at launch and Microsoft has repeatedly declined to restore it ("engineering difficulties and lack of public demand" — widely disbelieved). [r/Windows11Answers](https://www.reddit.com/r/Windows11Answers/comments/1n95s10/about_the_missing_features_on_windows_11/) · [Hacker News](https://news.ycombinator.com/item?id=30992112) · [Neowin](https://www.neowin.net/editorials/microsoft039s-argument-for-not-allowing-us-to-move-the-windows-11-taskbar-makes-no-sense/)
- No resizing, only one row, can't place pins on the right. [r/Windows11 "taskbar is a nightmare"](https://www.reddit.com/r/Windows11/comments/qidtmb/windows_11_taskbar_is_a_nightmare/)
- Vertical-monitor users excluded: one position setting applied to all screens; even ex-Windows leadership called the vertical taskbar "not usable yet". [r/pcmasterrace](https://www.reddit.com/r/pcmasterrace/comments/1x89npi/not_usable_yet_former_windows_boss_calls_out/)

**Opportunity:** as an overlay window we can freely offer top/bottom/side placement, per-monitor position, and size control — the single most demanded stock feature becomes our easiest win.

## T2. Button semantics & grouping
- "Don't combine taskbar icons" came back nerfed; no button labels, so five Explorer windows read as one icon. [r/Windows11](https://www.reddit.com/r/Windows11/comments/1n5tncl/will_ms_ever_change_the_taskbar_to_how_it_once/) · [Neat Net Tricks StartAllBack review](https://www.neatnettricks.com/startallback-review/)
- Can't drag files onto taskbar apps (send-to-app gesture lost). [r/Windows11](https://www.reddit.com/r/Windows11/comments/qidtmb/windows_11_taskbar_is_a_nightmare/)

**Opportunity:** optional labels, clean ungroup/group toggle, hover previews; file→app drop as a fast-follow (overlay drag-and-drop needs a native drop target outside WebView2 — deliberately sequenced).

## T3. Right-click context-menu clawbacks
- Two-step/trimmed context menus are a standing complaint; restoring full menus is a headline selling point of paid tools. [r/Windows11 "About the nerfed taskbar"](https://www.reddit.com/r/Windows11/comments/r7rgvb/about_the_nerfed_taskbar/) · [Neat Net Tricks](https://www.neatnettricks.com/startallback-review/)

**Opportunity:** rich, instant context menus (pinned-app actions, window lists, bar settings) are cheap in HTML/CSS and directly answer a known pain.

## T4. Search pollution (the big one)
- Search is stuffed with Bing web results, ads, trending searches and highlights; people resort to **firewall-blocking bing.com** to get a clean local search. [r/Windows11](https://www.reddit.com/r/Windows11/comments/132z05e/do_yourself_a_favor_you_can_disable_the_start/) · [MakeUseOf](https://www.makeuseof.com/windows-search-gets-so-much-better-once-you-stop-it-searching-the-internet/) · [How-To Geek](https://www.howtogeek.com/windows-11-search-box-less-ads-clearer-results/)
- Microsoft only shipped a web-results kill toggle in 2026 after years of resistance — proof the demand was real and ignored. [PCMag](https://www.pcmag.com/news/microsoft-to-let-windows-11-users-disable-web-results-in-search-build-2026) · [Windows Latest](https://www.windowslatest.com/2026-06-07/microsoft-is-letting-you-kill-bing-in-windows-11-search-after-years-of-forcing-it-on-every-pc/)

**Opportunity:** position our search as **local-first, zero ads, instant** — apps + files + your own AI, nothing Microsoft ships you. This is the emotional core of the product.

## T5. System-tray chaos
- Hidden-icons flyout resets itself, icons re-hide after app updates, no right-click on the chevron, no true "always show all icons". Users are openly begging. [r/Windows11](https://www.reddit.com/r/Windows11/comments/179z0rl/microsoft_for_the_love_of_god_please_stop/) · [r/Windows11](https://www.reddit.com/r/Windows11/comments/1g94z1u/always_show_all_icons_and_notifications_on_the/) · [r/windows](https://www.reddit.com/r/windows/comments/13fk4eq/am_i_the_only_one_being_driven_mad_by_the/) · [r/Windows11](https://www.reddit.com/r/Windows11/comments/1jk208l/option_to_show_all_tray_icons/) · [r/Windows11](https://www.reddit.com/r/Windows11/comments/1itusqk/is_it_possible_to_completely_disable_the_show/)
- Community mods exist purely to hide tray chrome (bell, chevron). [r/Windows11](https://www.reddit.com/r/Windows11/comments/1gcuf8y/a_new_mod_to_easily_hide_system_tray_icons_the/)

**Opportunity:** tray mirroring with user-controlled persistence (icons stay where you put them, show-all option) — a known hard spot in overlay apps; even best-effort stability beats stock.

## T6. Reliability & performance
- Taskbar flicker (esp. fullscreen, transparency-related), wrong-monitor glitches, lag under load where even the taskbar dies; classic fix is "restart Explorer". [FB/Windows11 answers](https://www.facebook.com/fb-answers/windows-11-taskbar-flickering/) · [r/WindowsHelp](https://www.reddit.com/r/WindowsHelp/comments/1memo1k/solved_windows_11_taskbar_flickers_while_in/) · [Neowin](https://www.neowin.net/news/microsoft-reveals-why-the-most-obvious-windows-performance-trick-doesnt-work/) · [DisplayFusion 2026 complaints](https://www.tryorbye.com/products/displayfusion)

**Opportunity:** an overlay that crashes just vanishes (stock taskbar takes the shell with it) — add an auto-restart watchdog and market "never blocks your desktop". Lightweight is a feature.

## T7. Clutter & loss of control
- 2025 sentiment summary: "Too many bugs. Too many changes. Too little control" — widgets, Copilot pushes, tips, suggested content erode trust. [r/Windows11](https://www.reddit.com/r/Windows11/comments/1q0bph3/2025_has_been_a_disaster_for_windows_11_as/)

**Opportunity:** our bar ships **only what the user enables**. No widgets, no suggestions, no telemetry nagging. Config = everything, noise = nothing.

## T8. Demand evidence (people pay for this)
- ExplorerPatcher: ~**42 million downloads**, free, still growing. [Windows Central](https://www.windowscentral.com/software-apps/explorerpatcher-windows-11-customization)
- StartAllBack ($4.99) and Start11 ($10) sustain paid businesses on taskbar fix demand alone. [Neat Net Tricks](https://www.neatnettricks.com/startallback-review/) · [XDA](https://www.xda-developers.com/reasons-startallback-better-than-start11-customizing-windows/) · [Stardock](https://www.stardock.com/products/start11/)
- The three tools conflict with each other — users must pick one; a polished open overlay with search+AI has whitespace. [ExplorerPatcher issue #4984](https://github.com/valinet/ExplorerPatcher/issues/4984)

## Open gaps (researched thin — flagged honestly)
- Notification-center complaints surfaced only via low-quality sources in this pass; if notifications matter for v1 scope, do a dedicated pass.
- Game-mode/fullscreen behavior of overlay bars (exclusive fullscreen interactions) — should be validated in architecture stage.
