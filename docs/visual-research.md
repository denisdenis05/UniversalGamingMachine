# Visual research and design direction

Research date: 2 December 2026. Screenshots were downloaded and visually inspected, rather than relying only on search descriptions. Reference images remain outside the application; no Sony or Valve artwork is redistributed or used in the shell.

## References inspected

1. [Sony: Welcome Hub documentation](https://www.playstation.com/en-us/support/account/welcome-hub/) and its [official annotated screenshot](https://gmedia.playstation.com/is/image/SIEPDC/support-welcome-hub-12mar25$en?$1600px$). Inspected the actual 1600 × 900 screenshot. Sony documents customizable widgets and backgrounds, X confirmation and shoulder-button resizing. The image shows a dark textured background, white typography, translucent charcoal surfaces and a double light focus outline. Its widget density is deliberately **not** adopted for this project's minimal screens.
2. [Sony: first look at PS5 UX](https://blog.playstation.com/2020/10/15/first-look-playstation-5s-next-generation-user-experience/) and its [official walkthrough thumbnail](https://i.ytimg.com/vi/7TBPrYJDoDE/maxresdefault.jpg). Inspected the actual thumbnail: a sparse dark field, soft gold/white particles and a large isolated controller prompt. Sony describes fast navigation and immediate system access with the PS button. These are useful principles for a shell that gives games foreground focus.
3. [Valve: updated Big Picture announcement](https://store.steampowered.com/news/app/593110/view/3394051164709183116) and [official original screenshot](https://clan.akamai.steamstatic.com/images/27766192/bd3040bfc111f9a345544034d7a986df850888a1.png). Valve introduced the Steam Deck-derived controller-first interface for handheld and docked use. A contemporary [PC Gamer screenshot](https://cdn.mos.cms.futurecdn.net/56DCasscyztF589Utiqy9i-2560-80.jpg) was also inspected at full size to examine its persistent footer and selected-item hierarchy.
4. [Valve: October 13 client release notes](https://store.steampowered.com/news/posts/?enddate=1791935003&feed=steam_community_announcements) document the optional Big Art home mode. Inspected [Valve's current official screenshot](https://clan.fastly.steamstatic.com/images/4397053/03ebb301c5968af4cccce2854fbff30f91747e07.png) surfaced from [Steam Client Beta announcements](https://steamcommunity.com/groups/SteamClientBeta/announcements). It places oversized game artwork behind a lower cover carousel, with system information above and a stable controller footer below. This confirms that the older 2022 grid is not the only current visual reference.

These are visual observations, not access to either company's internal design specification. Font names, exact spacing, easing curves and measured color values cannot be established from screenshots; the values below are original recommendations.

## Observations and synthesis

| Area       | PS5 observation                                                      | Big Picture observation                                    | Decision for this shell                                                                  |
| ---------- | -------------------------------------------------------------------- | ---------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Typography | Light, spacious sans serif; quiet secondary labels                   | Stronger sans serif headings and compact controller labels | Clear sans serif, mostly regular weight, large prompt and restrained semibold navigation |
| Color      | Near-black foundation, white focus, atmospheric blue/gold highlights | Navy/charcoal framing; artwork supplies most color         | Midnight navy with one cool cyan accent; no game artwork needed                          |
| Navigation | Horizontal content relationship; focus is clearly isolated           | Large horizontal carousel and persistent footer            | Four fixed top text tabs; one obvious screen action                                      |
| Hierarchy  | Main content has substantial breathing room                          | Selected cover grows and receives an outline               | Large central action, active-tab underline, dimmer inactive labels                       |
| Background | Soft particles/textures; translucent dark panels                     | Blurred/dimmed artwork and gradients protect text          | CSS radial gradients, very slow ambient movement; no bitmap dependency                   |
| Focus      | Light outline distinct from unfocused surfaces                       | Selected cover has size and outline change                 | Bright outline on actual action; active tab distinguished separately                     |
| Hints      | PlayStation symbols consistently identify actions                    | Stable lower controller command strip                      | Shared PlayStation glyph footer in a fixed safe area                                     |
| Density    | Modern Welcome Hub can be dense                                      | Home includes feeds and secondary rows                     | Reject feed/card density; preserve the requested minimal scope                           |

## Original direction: Orbit

The identity is an atmospheric, quiet console shell. Its visual signature is a broad, soft orbital blue glow crossing a midnight field, sharply readable off-white type, and a short luminous line marking the current destination. Avoid copying PlayStation branding, Steam chrome, promotional feeds, dashboard cards or platform logos. The Steam pages contain only the required launch instruction, shared navigation and controller hints. Library remains an honest empty state.

### Tokens

Recommended CSS tokens at a 1920 × 1080 reference viewport:

```css
--color-bg: #070b15;
--color-bg-deep: #04070d;
--color-surface: rgba(18, 29, 47, 0.86);
--color-text: #f3f6fc;
--color-muted: #a4afc2;
--color-dim: #78859d;
--color-accent: #8bdcff;
--color-glow: rgba(48, 113, 195, 0.23);
--color-focus: #f3f6fc;
--color-error: #ffb4b4;
--font-family: "Inter", "Noto Sans", system-ui, sans-serif;
--font-display: 3.5rem; /* 56px at reference size */
--font-heading: 2.5rem;
--font-nav: 1.5rem;
--font-body: 1.375rem;
--font-hint: 1.125rem;
--space-1: 0.5rem;
--space-2: 1rem;
--space-3: 1.5rem;
--space-4: 2rem;
--space-6: 3rem;
--space-8: 4rem;
--safe-x: 5vw;
--safe-y: 5vh;
--radius-control: 0.75rem;
--radius-pill: 999px;
--focus-ring: 0 0 0 2px #070b15, 0 0 0 5px #f3f6fc;
--motion-quick: 100ms;
--motion-focus: 160ms;
--motion-screen: 240ms;
--ease-out: cubic-bezier(0.2, 0.8, 0.2, 1);
```

Use the system font fallback when Inter is not bundled. Do not fetch a font at runtime. Main body text should stay at least 22 logical pixels at 1080p; supporting hint labels at least 18. Scale the entire type/spacing system proportionally for 4K while respecting compositor logical scaling. Do not assume a 4K display necessarily reports 3840 CSS pixels. Avoid viewport-only text sizing that becomes unreadable in a development window; use bounded scaling.

### Shared components

- `AmbientBackground`: fixed dark base, two broad radial gradients and one faint orbital arc. Purely decorative and pointer inert.
- `TabNavigation`: exactly Steam 1, Steam 2, Library, Settings, using configured labels. Text tabs between compact L1/R1 shoulder glyphs. Active label is fully bright and carries a short cyan underline; inactive labels remain legible. No tab boxes.
- `ButtonGlyph`: consistent geometric Cross, Circle, D-pad, PS/home and shoulder shapes; decorative glyph accompanied by readable action text. Do not depend on a proprietary icon font or substitute Xbox labels.
- `ControllerHints`: one stable footer with Cross/Confirm, Circle/Back and PS/Home where relevant. Hints do not move as screens change.
- `SteamLaunchScreen`: a single large centered instruction, with the Cross glyph integrated into “Press X to open Steam {name}”. Treat this as the one primary action and provide immediate pressed/loading feedback.
- `EmptyState`: short Library title and clear future-library placeholder, no fake cover art.
- `SettingsRows`: sparse aligned read-only rows for actual controller/configuration/version information, with no needless cards.
- `ErrorDialog`: compact dark modal, concise error text, one obvious Circle/Close action. It receives focus and restores the previous focus on dismissal.

### Motion

Focus response begins immediately, using opacity/outline changes in 100–160 ms. A screen change may fade and move by at most 8 logical pixels over 240 ms; input must never wait for animation completion. Avoid large zoom, parallax or direction-reversing spring effects. Background drift takes 25–40 seconds and has low amplitude; pause it while the shell is unfocused. Honor `prefers-reduced-motion` by removing drift and translation and keeping an immediate or brief fade. Animate transforms/opacity rather than layout.

### Navigation and focus

Keep one centralized input map. L1/R1 change tabs and wrap; D-pad/left stick navigate focusable elements; Cross activates on the press edge; Circle dismisses a modal or returns focus to the tab row. A tab change places focus on the screen's meaningful action; Library and read-only Settings can leave focus on the current tab. The selected tab is persistent navigation state, while the focus ring identifies the next Cross action. These states must remain distinguishable.

On return from a game, restore the current tab and previous focus, reset held-button state and require release before accepting a new Cross action. Background input must not change tabs or trigger launch actions. Modal errors trap navigation until dismissed. Use semantic buttons and tabs and keep keyboard behavior consistent with controller behavior.

### Television checks and constraints

Keep essential controls within 5% safe margins. Target text/background contrast of at least 4.5:1 for normal text and 3:1 for large text and focus indicators; validate rendered gradients, rather than only token pairs. Never communicate selection solely through color: use underline, weight and outline. Test at actual 1080p and 4K output, logical scaling 1×/2× and a typical sofa viewing distance. No ordinary screen should scroll. Long configured names should wrap gracefully in the central prompt and remain identifiable in tabs; apply a documented reasonable configuration length limit rather than allowing clipping.

No physical TV, compositor session or controller was available to this research agent. The proposed sizing, motion and focus behavior require a hardware usability pass; screenshots alone cannot validate viewing distance or motion comfort.
