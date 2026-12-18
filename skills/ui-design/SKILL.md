---
name: ui-design
description: Unified UI/UX and frontend design skill covering intentional visual direction, anti-slop restrained design limits (build and cleanup), escaping cliché defaults, responsive/accessible production UI, design intelligence, game HUDs/menus, and WCAG/ARIA audits.
---

# UI Design

Single hub for visual direction, restrained anti-slop design, production frontend UI, game UI, and accessibility audits.

## Mode Routing

Read the relevant reference doc when needed:

| Mode | Reference | Use when |
| --- | --- | --- |
| **Creative anti-cliché** | `references/antialgorithm.md` | Open-ended naming, visual style, palette, layout, or copy feels generic/safe |
| **Art direction** | `references/frontend-design.md` | Designing new UI or reshaping an existing interface with strong aesthetic intent |
| **Production UI engineering** | `references/frontend-ui-engineering.md` | Responsive layouts, component architecture, state, production polish |
| **Design intelligence** | `references/ui-ux-pro-max.md` | Choosing styles, palettes, font pairings, UX rules, charts, or stack patterns |
| **Game UI & HUDs** | `references/game-ui-frontend.md` | Browser-game HUDs, menus, overlays that protect the playfield |
| **Accessibility (WCAG/ARIA)** | `references/accessibility-auditor.md` | WCAG 2.1 AA/AAA audits, ARIA, keyboard nav, screen readers, focus states |

## Restrained / Anti-Slop Mode (Build & Cleanup)
When asked for minimal, non-templated, or anti-slop UI (or stripping generic AI styling), apply these hard limits unless the brief explicitly overrides them:
1. **Fonts:** No Inter, Instrument Serif, Geist, or monospace labels/numbers/meta text. Use one family (or two clearly distinct families) in **Regular and Bold only** — no Light, Medium, Semibold, Black, or italics.
2. **Type scale:** **Four sizes max** (e.g. Display, Title, Body, Label). No micro captions tucked under widgets.
3. **Palette:** **Two hues max, three tonal shades max** (background included). No gradients, no extra tints. Write the three tokens before building.
4. **Copy:** No em dashes (`—`). Use commas, colons, periods, or parentheses. Keep text in plain sentences, not strings of tiny labels.
5. **Shapes & chrome:** No pills (square or small consistent radius). No outlined cards around every item. No hairline dividers/rules between sections. Separate with space, alignment, weight, or shade. Only a single outline for focus states.
6. **Motion & ornament:** No entrance effects, hover movement, scroll reveals, pulsing, or intricate decorative SVG line art. Every interactive state is a static state.

*Cleanup pass:* strip every tell above first, define the 3 color tokens / 2 weights / 4 sizes, rebuild hierarchy purely with size, weight, shade, and space, then verify at narrow widths.

## Browser & Adjacent Tool Routing
- For live React/Next.js performance tuning, use the standalone `react-best-practices` skill.
- For live DOM/a11y/LCP inspection, use the `chrome-devtools` MCP (and its plugin `a11y-debugging` / `debug-optimize-lcp` skills).
- For automated UI regression flows, use the `playwright` MCP.
