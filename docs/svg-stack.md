# SVG design stack — 2026-12-18

Eight pinned skills and six MCP catalog entries for SVG work, added from the
2026-12-18 recommendations. Everything is pinned to an upstream commit; the
account-dependent servers are registered **disabled** and stay that way until
you sign in deliberately.

## Skills

| Skill | Upstream (pinned commit) | Best for |
| --- | --- | --- |
| `draw-better-svg` | `arlinamid/draw-better-svg@5e65ee36fb4a` | Iterative design: local review server with pin comments, background toggles, drawing markup and animation timeline scrubbing sent back to the agent |
| `svg-skill` | `linyaosky/svg-skill@2103b92cb47f` | Production UI markup: icons, charts, flowcharts, progress rings, email-safe inline SVG, `.tsx`/`.vue` exports |
| `logo-design-skill` | `kaankiziltug/logo-design-skill@9e92d677c1c4` | Logos and brand systems: 1,432-logo reference library, PNG rendering audits, presentation boards, mandatory 3-concept approval gate |
| `diagram-design` | `cathrynlavery/diagram-design@f2013f5efdae` | Brand-matched editorial diagrams as self-contained HTML + SVG, with draw.io/Mermaid/Excalidraw/PlantUML importers |
| `svg-diagram` | `bybit-exchange/svg-diagram@c30c9e3bc9a7` | Strict technical and CJK-friendly diagrams: one linted house style, explicit Bézier arrowhead rules, semantic state colours |
| `svg-animations` | `supermemoryai/skills@529d3bd632ba` | Motion: SMIL vs. CSS, matching path commands for morphing, `getTotalLength()`, GPU-composited transforms, `prefers-reduced-motion` |
| `icon-system-skill` | `bilioveloso/icon-system-skill@033aa954bae2` | Cohesive UI icon systems: one library per project, `currentColor`, optical sizing, stroke-to-typeface matching, SVGO, 44×44 touch targets, ARIA |
| `svg-generator` | `tjboudreaux/cc-skills-svg-generator@17ce4d084bad` | QuiverAI text-to-SVG and raster vectorization; paired with the local `svg-generator` MCP below |

`logo-design-skill` needs one literal fixup: upstream declares `name: logo-design`
while the installed id is `logo-design-skill`, so `data/fixups.tsv` rewrites the
frontmatter name on install. `svg-animations`, `icon-system-skill` and
`svg-generator` have no upstream LICENSE file and are recorded as `Unspecified`.

## Vector MCP servers

All six are in `data/mcp.json` with `enabled: false`. They are written into each
agent's config as disabled entries; enabling one is a separate, deliberate step.

| Name | Type | Launch / endpoint | Needs before enabling |
| --- | --- | --- | --- |
| `recraft` | remote | `https://mcp.recraft.ai/mcp` | Recraft OAuth sign-in; plan credits |
| `ideogram` | remote | `https://mcp.ideogram.ai/mcp` | Ideogram OAuth sign-in; workspace credits |
| `svg-generator` | local | `uvx svg-generator-mcp` | `uvx` and `QUIVER_API_KEY` in the agent process environment (never stored in the repo) |
| `svggenie` | remote | `https://svggenie.com/mcp` | SVG Genie OAuth 2.1 or a dashboard `sgak_` key |
| `svgmaker` | remote | `https://mcp.svgmaker.io/mcp` | SVGMaker OAuth sign-in; a local key-based alternative is `npx -y @genwave/svgmaker-mcp` with `SVGMAKER_API_KEY` |
| `figma` | remote | `https://mcp.figma.com/mcp` | Figma OAuth sign-in; source of truth must already live in Figma |

To enable one, change its `enabled` flag in your agent config (or in the catalog
before reinstalling), then restart the agent and complete its sign-in flow. The
`svg-generator` entry is additionally gated on `uv` and `QUIVER_API_KEY`; the
installer leaves it disabled until that key is exported and reports the reason.

## Use-case picks

- **Web/app engineering:** `svg-skill` + `draw-better-svg` + `icon-system-skill`.
- **Technical docs and architecture:** `diagram-design`, or `svg-diagram` when
  labels mix Latin and CJK or a strict geometry lint gate is wanted.
- **Branding and marketing:** `logo-design-skill` plus `recraft` for organic
  marks and spot illustrations (`ideogram`, `svggenie` or `svgmaker` are
  alternatives; `figma` is the right choice when designs already live there).

Skills that render to PNG or launch a preview loop (`logo-design-skill`,
`draw-better-svg`) are most useful with a vision-capable model, so the agent can
see overlapping paths, clipped labels and alignment bugs before finishing.

## Install and verify

```sh
./install.sh --skills --force   # downloads the eight pinned skill trees
./install.sh --mcp              # writes the six disabled MCP entries
./verify.sh                     # frontmatter, wiring and config parse
python3 -B -m unittest discover -s tests -p 'test_*.py'
```

Restart the agent after installing so it picks up the new skills. Connecting to
any of the hosted services still requires the account sign-in described above;
no credentials are kept in this repository.
