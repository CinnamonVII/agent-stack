---
name: restrained-design
description: Enforces a deliberately minimal visual vocabulary in UI and page work, Regular and Bold only, four type sizes, two colors, three shades, no motion, no pills, no borders, no dividers, no micro captions, no gimmick fonts. Use when building or reviewing any interface or page, especially to strip out generic AI-generated styling.
---

# Restrained Design

Work inside a deliberately small visual vocabulary. The constraints below are hard limits, not preferences. They apply to every screen, component, and state. If a brief explicitly asks for something on the list, follow the brief and state what you are overriding.

## What is banned, and what to do instead

**Inter, Instrument Serif, Geist, or any monospace face.** Pick one family that is none of these. A single family in Regular and Bold is the default. If two families read better, make them unmistakably different and still avoid the banned four. Never reach for a monospace face for labels, numbers, or meta text.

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

## Setup before building

1. Write the three color tokens and the two font cuts.
2. Write the four sizes and assign each one role.
3. Sketch hierarchy using only size, weight, shade, and space.
4. Confirm nothing in the layout depends on a divider or a border to be understood.

## Build rules

- Let whitespace do the structural work. Generous space beats an outline.
- Align consistently to one grid or edge.
- Use the accent shade once, on the element that matters most.
- Keep text in sentences, not strings of labels.
- Build every interactive state as a static alternative: default, hover, focus, active, disabled. Hover changes shade or nothing. Focus gets the single permitted outline.
- Check the result at narrow widths using the same four sizes.

## Review pass

Before finishing, look for:

1. Any banned font or monospace label.
2. Any em dash in visible copy.
3. Any pill shaped container.
4. Repeated card outlines or any rule used as a divider.
5. Any motion or transition.
6. Tiny text under components.
7. A third weight or a fifth size.
8. A fourth shade or a fourth hue.

Remove what you find. Then check that the hierarchy still reads with the decoration gone. If it does not, fix the size, weight, shade, or spacing rather than adding ornament back.
