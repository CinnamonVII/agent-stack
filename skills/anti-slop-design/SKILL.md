---
name: anti-slop-design
description: Detects and removes the tells of generic AI-generated interfaces, then rebuilds them under strict limits, Regular and Bold only, four type sizes, two colors, three shades, no pills, no borders, no dividers, no motion, no micro captions, no em dashes. Use when a design looks templated or when asked to make UI feel less AI-generated.
---

# Anti Slop Design

This is the same discipline stated as a cleanup pass. Generated interfaces cluster around a few recognizable tells. Remove them, then rebuild the page with a deliberately small vocabulary. The limits below are hard, not preferences.

## Tells to remove on sight

Inter, Instrument Serif, Geist, and monospace labels. Em dashes in copy. Pill shaped buttons and badges. An outlined card around every item. Hairline dividers between sections. Entrance animations and hover transitions. Intricate decorative line art. Tiny captions under components. Semibold and Light weights. A fifth type size. A fourth color or shade.

## What to use instead

**Inter, Instrument Serif, Geist, or any monospace face.** Pick one family that is none of these. A single family in Regular and Bold is the default. If two families read better, make them unmistakably different and still avoid the banned four. Never use a monospace face for labels, numbers, or meta text.

**The em dash.** Use a comma, colon, period, or parentheses. Rewrite the sentence if it still wants a dash. This applies to visible copy, code comments, and documentation.

**Pills.** No fully rounded buttons, chips, badges, or tags. Use square corners or a small consistent radius. If something reads as a tag, turn it into plain text with spacing around it rather than a container.

**Borders all over the place.** Do not wrap every item in an outlined card. Separate things with space, alignment, a change of weight, or one of your three shades. A single outline is acceptable only as a focus state, never as decoration.

**Animation.** No entrance effects, no transitions, no hover movement, no scroll reveals, no pulsing. A state change is shown as a different static state. If the user asks for motion, confirm before adding it.

**Complex line art.** No detailed SVG illustrations, hairline diagrams, decorative line patterns, or intricate icons. Use type, a simple solid shape, or empty space. Icons, if needed, are one consistent weight and geometrically simple.

**Micro text beneath UI components.** No tiny captions under buttons, inputs, cards, or images. Put the needed words inside the component or in the surrounding body copy. If a caption is genuinely required by the content, make it body text, not a footnote attached to a widget.

**More than Regular and Bold.** Two cuts only. No Light, Medium, Semibold, Black, or italics. When hierarchy is needed, change size, weight between those two, color shade, or space.

**More than four type sizes.** Four steps total for the entire design. Suggested roles: Display, Title, Body, Label. Label is for text inside components, not decorative small print. If a fifth size seems necessary, reuse one of the four and change weight or shade instead.

**More than two colors, or more than three shades.** Two hues at most, three tonal values at most across the whole palette, background included. Write the three tokens down before building and use nothing else. No gradients, no extra tints, no status colors beyond the three. Keep contrast accessible within those limits.

**Dividers.** No horizontal rules, hairlines, or border-bottom separators between sections. Use vertical space, a shift in alignment, or a background shade from your three.

## Cleanup procedure

1. Strip every tell in the list above. Do not replace them one for one.
2. Write the three color tokens and the two font cuts.
3. Write the four type sizes and assign each one role.
4. Rebuild hierarchy using only size, weight, shade, and space.
5. Check that nothing needs a border or a divider to be understood.
6. Check every interactive state as a static alternative: default, hover, focus, active, disabled. Hover changes shade or nothing. Focus gets the single permitted outline.
7. Review at narrow widths with the same four sizes.

Remove what you find. Then check that the hierarchy still reads with the decoration gone. If it does not, fix the size, weight, shade, or spacing rather than adding ornament back.
