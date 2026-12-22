---
name: Reliquary
description: A gilt casket on lapis enamel. Scrolling opens it, and the app's own panels come out.
colors:
  lapis: "#122768"
  lapis-deep: "#0b1a4b"
  ivory: "#f6eeda"
  ivory-dim: "#e2e7f5"
  gilt: "#f0bd55"
  gilt-lit: "#ffd47c"
  enamel: "#dde7f3"
  enamel-line: "#a9bbd6"
  ink: "#0d1a44"
  ink-soft: "#2b3a68"
  rise: "#0a6247"
  fall: "#a01029"
typography:
  headline:
    fontFamily: "Grenze, Georgia, serif"
    fontSize: "clamp(42px, 4.6vw, 70px)"
    fontWeight: 600
    lineHeight: 1.04
  body:
    fontFamily: "Sofia Sans, Segoe UI, sans-serif"
    fontSize: "20px"
    fontWeight: 400
    lineHeight: 1.6
rounded:
  none: "0"
components:
  button:
    backgroundColor: "{colors.gilt}"
    textColor: "#1c1203"
    rounded: "{rounded.none}"
    padding: "0 34px"
    height: "60px"
  button-hover:
    backgroundColor: "{colors.gilt-lit}"
---

# Design System: Reliquary

## Overview

The logo is a jewelled casket, so the site is built around one. Medieval reliquaries were often gilt on blue enamel, which gives the palette: lapis ground, gilt object, garnet stones. The casket is a real 3D model. It opens as the visitor scrolls, and the app's own screenshots come out one at a time beside the text that explains them.

The site's job is downloads. The download button is in the first view and again at the end.

## Colors

- **Lapis** is the ground for the scene and screenshots. **Deep lapis** holds the questions and the ending.
- **Ivory** is text on lapis. **Dim ivory** is secondary text.
- **Gilt** marks the main action, link underlines and question headings. The rest of the gold comes from the casket and its border.
- **Enamel**, a pale cool blue, carries dense reading: the market board and the install note. Text there is **ink**.
- **Rise** and **fall** are for measured price movement. Rise also marks the recommended installer.
- Garnet belongs to the casket's stones. It is not an interface colour.

## Typography

Both families come from the app.

- **Grenze SemiBold** sets headings. The wordmark is RELIQUARY in Grenze SemiBold, spaced capitals, matching the app's header.
- **Sofia Sans** sets everything else. The app uses its condensed width; the site uses the regular width because it is easier to read in paragraphs.
- Do not use Grenze Gotisch. It is a different, blackletter typeface.
- Body text is 20px, or 19px on phones. Market figures are lining and tabular.

## The scene

- `site/casket.js` is the built scene. Its source is `scripts/site-casket/casket.src.js`, with the Blender scripts beside it.
- `site/casket/` holds the model, the still images shown while it loads, the gilt border and the closing render.
- Each `.beat` section is one stop. The scene reads the section positions, so the text stays ordinary HTML.
- With reduced motion, data saver or no WebGL, each section shows its own screenshot instead.
- Slower graphics drop resolution first, then the reflection.

## Layout

- Wide screens: text left, casket centre, panel right.
- Phones and portrait screens (`max-width: 760px` or `max-aspect-ratio: 19/20`): panel above, text below. The script uses the same query, so change both together.
- The gilt border strip separates the lapis and enamel sections.

## Do

- Show real app screenshots, with names and local paths hidden.
- Keep corners square and surfaces flat. Depth belongs to the casket.
- Check text against the scene at 360, 390, 820, 1024, 1280 and 1920 wide.

## Don't

- Bring back parchment, illuminated initials or roman-numeral chapters.
- Put text over the casket or a panel.
- Invent claims, testimonials or counts.
