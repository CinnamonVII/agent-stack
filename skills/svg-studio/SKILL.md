---
name: svg-studio
description: Unified SVG and vector graphics skill covering production SVG markup, icons, logos/brand marks, editorial and technical/CJK diagrams, SVG animations (SMIL/CSS), iterative SVG review, and AI text-to-SVG/vectorization routing.
---

# SVG Studio

Single hub for creating, reviewing, animating, and generating editable SVG assets.

## Mode Routing

Pick the smallest relevant guide and read only that file:

| Mode | Reference | Use when |
| --- | --- | --- |
| **Production markup** | `references/svg-skill.md` | Inline UI SVG, charts, progress rings, email-safe SVG, `.tsx`/`.vue` exports |
| **Iterative review & repair** | `references/draw-better-svg.md` | Inspecting, repairing geometry, or iterating with visual feedback |
| **Icon systems** | `references/icon-system-skill.md` | Library selection, sizing, optical alignment, stroke/weight matching, `currentColor`, ARIA |
| **Logos & brand marks** | `references/logo-design-skill.md` | Briefs, mark type choice, 3-concept gate, optical refinement, 16px/mono/reversed testing |
| **Editorial diagrams** | `references/diagram-design.md` | Brand-matched architecture/process/data diagrams as HTML+SVG, Mermaid/draw.io imports |
| **Technical / CJK diagrams** | `references/svg-diagram.md` | Strict technical diagrams with explicit geometry, Bézier arrowheads, CJK typography |
| **Motion & animation** | `references/svg-animations.md` | SMIL vs CSS, stroke-draw, path morphing, GPU transforms, `prefers-reduced-motion` |
| **AI SVG generation** | `references/svg-generator.md` | Text-to-SVG and raster-to-SVG vectorization via QuiverAI |

## Universal SVG Rules
- Always set an explicit `viewBox`, clean integer/simple coordinates, and semantic groups (`<g>`).
- Never embed raster images inside an SVG wrapper and call it vector.
- Use `currentColor` for UI icons; include accessible titles/labels or `aria-hidden="true"` when decorative.
- Respect `prefers-reduced-motion` for all animated SVGs.
- Visually inspect rendered output when creating logos, illustrations, or complex diagrams.

## MCP Routing (Vector & Design Servers)
All five AI vector servers below are **disabled by default** in `data/mcp.json` to avoid redundant credit/OAuth clutter; enable only the one you actually need:
- **`recraft`**: organic marks, spot illustrations, saved brand styles (OAuth, credits).
- **`ideogram`**: vector artwork, lettering, batch vectorization (OAuth, credits).
- **`svg-generator`**: QuiverAI text-to-SVG & vectorization (`uvx` + `QUIVER_API_KEY`).
- **`svggenie`**: `generate_svg`, `vectorize_image` (OAuth or `sgak_` key).
- **`svgmaker`**: hosted OAuth or local `@genwave/svgmaker-mcp`.
- **`figma`** (disabled): use when designs/variables already live in Figma.
- **`canva`** (enabled): use for marketing layouts, decks, and Canva-managed assets.
