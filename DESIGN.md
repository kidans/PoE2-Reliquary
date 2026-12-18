---
name: Reliquary
description: One smoke-browned vellum leaf on a soot-stone desk; features are chapters, screenshots are numbered plates, the download is the colophon.
colors:
  desk: "#16110d"
  desk-2: "#221a14"
  vellum: "#cdb48a"
  vellum-light: "#d8c299"
  vellum-burn: "#8c6c42"
  ink: "#1b140e"
  ink-soft: "#3b2e22"
  ink-faint: "#5a4734"
  minium: "#8a2312"
  minium-bright: "#a8321f"
  minium-pressed: "#6f1b0d"
  verdigris: "#264b30"
  seal-text: "#f3e6cc"
typography:
  title:
    fontFamily: "Grenze Gotisch, Alegreya, serif"
    fontSize: "clamp(64px, 10.5vw, 136px)"
    fontWeight: 800
    lineHeight: 0.86
    letterSpacing: "-0.01em"
  headline:
    fontFamily: "Grenze Gotisch, Alegreya, serif"
    fontSize: "clamp(36px, 4vw, 52px)"
    fontWeight: 600
    lineHeight: 1.02
  colophon:
    fontFamily: "Grenze Gotisch, Alegreya, serif"
    fontSize: "clamp(32px, 4vw, 48px)"
    fontWeight: 600
    lineHeight: 1.05
  lede:
    fontFamily: "Alegreya, Georgia, serif"
    fontSize: "clamp(20px, 1.7vw, 23px)"
    fontWeight: 400
    lineHeight: 1.5
  body:
    fontFamily: "Alegreya, Georgia, serif"
    fontSize: "19px"
    fontWeight: 400
    lineHeight: 1.55
  caption:
    fontFamily: "Alegreya, Georgia, serif"
    fontSize: "16px"
    fontWeight: 400
    lineHeight: 1.55
  rubric:
    fontFamily: "Alegreya SC, Alegreya, serif"
    fontSize: "17px"
    fontWeight: 700
    lineHeight: 1.55
    letterSpacing: "normal"
  seal-label:
    fontFamily: "Alegreya SC, Alegreya, serif"
    fontSize: "20px"
    fontWeight: 700
    letterSpacing: "0.04em"
  runic:
    fontFamily: "Noto Sans Runic, serif"
    fontSize: "15px"
    fontWeight: 400
    letterSpacing: "0.32em"
rounded:
  none: "0"
spacing:
  xs: "4px"
  sm: "10px"
  md: "18px"
  lg: "32px"
  xl: "clamp(48px, 7vw, 88px)"
components:
  seal:
    backgroundColor: "{colors.minium}"
    textColor: "{colors.seal-text}"
    typography: "{typography.seal-label}"
    rounded: "{rounded.none}"
    padding: "0 30px"
    height: "52px"
  seal-hover:
    backgroundColor: "{colors.minium-pressed}"
  seal-small:
    backgroundColor: "{colors.minium}"
    textColor: "{colors.seal-text}"
    padding: "0 22px"
    height: "40px"
  ink-link:
    textColor: "{colors.ink}"
    typography: "{typography.body}"
  ink-link-hover:
    textColor: "{colors.minium}"
  leaf:
    backgroundColor: "{colors.vellum}"
    textColor: "{colors.ink}"
    rounded: "{rounded.none}"
    padding: "0 clamp(20px, 6vw, 96px) 56px"
    width: "1240px"
  field-select:
    backgroundColor: "{colors.vellum-light}"
    textColor: "{colors.ink}"
    rounded: "{rounded.none}"
    height: "42px"
    padding: "0 12px"
  period-tab:
    backgroundColor: "transparent"
    textColor: "{colors.ink-soft}"
    height: "42px"
    padding: "0 16px"
  period-tab-active:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.vellum-light}"
  mover-row:
    textColor: "{colors.ink}"
    padding: "10px 0"
---

# Design System: Reliquary

## Overview

**Creative North Star: "The Saga Codex"**

The site is a single smoke-browned vellum leaf lying on a soot-stone desk. There is no hero-plus-feature-grid: features are numbered chapters (I to V), app screenshots are numbered plates inside double ink rules, and the download is the colophon at the foot of the page. Everything is iron-gall ink and red rubrication on aged skin. The one living, interactive thing, the market ledger, is set in the same ink as the prose so live data reads as a ledger entry rather than a dashboard.

Density is calm and long-form: a 34em reading measure, generous chapter padding, thin hairline rules instead of boxes. The world is decorated on purpose (burned edges, grain, a diamond knot at every chapter break, a vine-inked initial, Elder Futhark marginalia) because the brand asks for a Nordic runic identity that is "decorated, not completely clean". Decoration lives at edges and rules; text columns stay plain.

**Key Characteristics:**
- One leaf, one desk: the page is a single clipped vellum sheet (max 1240px) over a dark ground.
- Rubrication carries all emphasis: red (minium) for numerals, initials, labels, the primary action; ink for everything else.
- Zero radius everywhere; shape comes from notched ends, ruled doubles and an irregular torn edge.
- Flat surfaces. Only the leaf itself casts a shadow, onto the desk.
- Single authored motion: the title initial's vine is inked in on load.

## Colors

A two-ground palette: near-black brown desk, tan vellum leaf, three inks (black-brown, red, green). Strategy is restrained and tonal: ink at several strengths on one parchment, with minium as the only accent and verdigris reserved for gain.

### Primary
- **Minium Red** (`#8a2312`): the rubric colour. Seal buttons, chapter numerals, drop caps, dt labels in the ledger, the logotype, losers heading and negative change, underline of ink-links, the short state rule, the colophon line. Bright variant (`#a8321f`) is only the focus outline; pressed seal is `#6f1b0d`.

### Secondary
- **Verdigris** (`#264b30`): gains only. The rising column heading, positive change, and the live feed-status text in the hero. Never decorative.

### Neutral
- **Soot Desk** (`#16110d`): page ground and the plate image backing; also theme-color. A radial lift (`#2c221a`) glows at the top, with an SVG fractal-noise grain over it. `#221a14` is declared as desk-2 but unused by rules.
- **Smoked Vellum** (`#cdb48a`): the leaf. Overlaid with a burned-edge vignette (`rgb(92 62 30 / .38)`), two darker stains (`vellum-burn #8c6c42` at ~.2) and fractal grain.
- **Pale Vellum** (`#d8c299`): inputs and the active tab text; the one lighter value on the leaf.
- **Iron-Gall Ink** (`#1b140e`): primary text, plate borders, heading ink, active tab ground.
- **Soft Ink** (`#3b2e22`): lede, captions, nav, secondary prose.
- **Faint Ink** (`#5a4734`): meta lines, terms, fine print, secondary mover text.
- **Rule** (`rgb(27 20 14 / .55)`) and **Faint Rule** (`rgb(27 20 14 / .22)`): all dividers, as translucent ink so they sit in the vellum texture.
- **Seal Text** (`#f3e6cc`): label colour on red seals only.

### Named Rules
**The Rubric Rule.** Red marks what is numbered, labelled, or clickable-as-action: chapter numerals, drop caps, dt keys, plate numbers, the seal. Body prose is never red.
**The Gain-Green Rule.** Green means measured upward movement or live-feed OK, nothing else.
**The Translucent Ink Rule.** Dividers are the ink colour at partial alpha, never a separate grey.

## Typography

**Display Font:** Grenze Gotisch (600, 800; fallback Alegreya, serif), the bookhand for title, chapter headings, drop caps, logotype, initial and ledger-state headings.
**Body Font:** Alegreya (400, 400 italic, 500, 700; fallback Georgia, serif).
**Rubric Font:** Alegreya SC (500, 700), small caps for nav, labels, seal text, column heads, plate numbers.
**Marginalia Font:** Noto Sans Runic, Elder Futhark transliteration in the right margin only.

**Character:** a blackletter-inflected display against a humane calligraphic text face, with small caps doing all the labelling work so no uppercase-tracked eyebrows are needed. Body figures are old-style proportional (`oldstyle-nums proportional-nums`); the market board switches to lining tabular so prices align.

### Hierarchy
- **Title** (800, `clamp(64px, 10.5vw, 136px)`, 0.86): the single H1; drop-capital "R" is an SVG, "eliquary" follows in text. Mobile: `clamp(52px, 17vw, 80px)`.
- **Headline** (600, `clamp(36px, 4vw, 52px)`, 1.02, balanced): chapter H2s. Numeral inside is Grenze 800 in red.
- **Colophon line** (600, `clamp(32px, 4vw, 48px)`, 1.05, red, max 18em).
- **Lede** (400, `clamp(20px, 1.7vw, 23px)`, 1.5, soft ink, max 30em).
- **Body** (400, 19px / 18px under 640px, 1.55). Chapter prose capped at `--measure` 34em.
- **Caption** (italic 16px, soft ink): plate figcaptions and glosses.
- **Rubric label** (Alegreya SC 700, 15 to 20px): dt keys, column heads, seal labels (20px, +.04em), nav (17px 500), terms line (16px).
- **Ledger names/prices**: Alegreya 500 names; prices 700.
- **Runic gloss** (15px, +.32em, vertical-rl, ink at .45 alpha).

### Named Rules
**The Small-Caps Label Rule.** Labels are Alegreya SC at normal case with the real small-caps face, never uppercase-with-tracking, never a separate eyebrow above headings.
**The Drop-Cap Rule.** Each chapter's first paragraph opens with a 4.1em Grenze 800 red drop cap, floated left. One per chapter.

## Layout

A centred leaf (max 1240px) on a desk with `clamp(0px, 3vw, 48px)` side padding; the leaf's own inner padding is `clamp(20px, 6vw, 96px)`. Sections are two-column CSS grids: opening 1.25fr / .75fr; chapters 1fr / 1.05fr, with the map chapter flipped to 1.15fr / 1fr (plate left, text right). Vertical rhythm is chapter padding `clamp(48px, 7vw, 88px)` with a faint top rule, internal gaps of 28 to 64px, and 18px paragraph spacing. Plate grid is three columns, 44px by 36px gaps. The market ledger is a two-column pair (Rising / Falling) with `clamp(24px, 4vw, 56px)` gap; each list scrolls at 520px.

Responsive rules, observed:
- **At 980px and below:** opening, chapters and flip chapter collapse to one column; flipped plate reorders after the text (`order: 2`); tall plate caps at 560px; runic edge gloss hides; plate grid goes to two columns.
- **At 640px and below:** body 18px; the leaf's torn clip-path is removed (flat rectangle); running head wraps with nav on its own full-width row and the small seal pushed right; market lists and plate grid go single-column; mover rows drop the price block under the name; ledger-facts stack dt over dd; select and controls go full width.

### Named Rules
**The Single Leaf Rule.** Never add a second surface colour behind content. Sections divide by ruled lines and the chapter diamond, not by cards or tinted bands.

## Elevation & Depth

Flat by default. Depth exists only at the page scale: the leaf floats over the desk with `box-shadow: 0 24px 60px -18px rgb(0 0 0 / .75), 0 4px 12px rgb(0 0 0 / .4)`. Inside the leaf nothing has a shadow; separation comes from hairlines (1px faint rule), heavier 2px rules above lists, `3px double` rules under the running head and above the colophon, and plates framed by a 1px ink border plus a 1px outline offset 5px (a double ink rule). Texture (grain, stains, burned vignette) stands in for lighting.

### Named Rules
**The Desk-Shadow-Only Rule.** Only the leaf casts a shadow. Components inside it are flat and ruled.

## Shapes

Radius is zero throughout (selects, tabs, plates, leaf). Silhouette is made by clipping: the leaf is an irregular torn polygon on desktop; seals are hexagonal-ended blocks with 10px notches at left and right midpoints (`clip-path: polygon(10px 0, calc(100% - 10px) 0, 100% 50%, ...)`). Chapter breaks carry an 18px rotated diamond (vellum fill, 1px rule border) centred on the top rule. Image frames are rectangular double rules. Icon fallbacks are 32px squares with a 1px rule border.

## Components

### Seal (primary button)
A rubricated block with notched ends, the one primary action. Minium ground, `#f3e6cc` Alegreya SC 700 20px label, +.04em tracking, 52px tall, 30px side padding. Hover darkens to `#6f1b0d` over 160ms ease-out. `.seal--small` is 40px / 16px / 22px padding, used in the running head (pushed right on mobile). Focus: 2px bright minium outline, 3px offset (global `:focus-visible`).

### Ink Link
Secondary action: inherited font, ink colour, underlined with a 2px minium line, 4px offset. Hover turns text to minium. Also used as the Refresh button in the market meta line.

### Running Head
Flex row: bookhand logotype "Reliquary" (28px, 800, minium) left, nav of small-caps chapter links with red roman numerals auto-margined right, then the small seal. Bottom edge is a `3px double` rule. Nav links are soft ink, red on hover.

### Plate
Figure with a screenshot in an ink double frame (1px border + outline offset 5px, desk-coloured backing), italic caption below prefixed by a red small-caps "Plate N" in `.plate-no`. Variants: `--tall` (max 760px, cover, top-anchored), `--detail` (max-width 574px), `--strip` (top margin 28px), and the three-up `.plate-grid` (4/3 crop, top-anchored). Images link to the full file.

### Chapter
Grid section with a faint top rule and a centred diamond. H2 is bookhand with a red Roman numeral (`I.`). First paragraph opens with `.drop`. Side margin notes are `.gloss--note`: 16px italic soft ink, hairline left border, 18px left padding, 24em max, bold lead in small caps red.

### Ledger Facts
`dl.ledger-facts`: a 2px rule above, rows with an 11em dt column and fluid dd, 10px vertical padding and a faint bottom rule. dt in red Alegreya SC 700 17px; dd 17px. Collapses to stacked at 640px.

### Market Ledger
Head: H2 plus summary left; controls right (league select, period segmented tabs). Select and tabs are square, 1px ink border, 42px tall; select ground is pale vellum, active tab inverts to ink ground with pale vellum text. Meta line is 16px faint ink. State block (`.market-state`) is centred between a 2px rule and a faint rule, with a 60x3px minium bar and a 28px bookhand message (red on error). Mover columns have a 2px-ruled small-caps heading (green Rising, red Falling). A mover row is a 3-part grid: 32px icon (square fallback with initial), name (500, ellipsis) with 15px faint subline, and a right-aligned value block in lining tabular numerals: bold primary price with 20px currency icon, 14px baseline price, bold change coloured green or red, 14px small-caps confidence. Rows divided by faint rules; lists scroll at 520px with thin ink-faint scrollbar. At 640px the row becomes icon plus name, with the value block under it.

### Colophon
Centred footer under a `3px double` rule: 32 to 48px red bookhand line, centred seal plus ink-link, then 15px faint-ink fine print (max 46em).

### Motion
One authored moment, gated by `prefers-reduced-motion: no-preference`: the initial's two vine paths draw in via `stroke-dashoffset` over 1.6s with `cubic-bezier(0.16, 1, 0.3, 1)` (second vine delayed .25s), and three berries blot in (scale .4 to 1, opacity, 0.5s ease-out at 1.2s). Seal hover colour transitions in 160ms. Page anchor scrolling is smooth with 24px scroll padding. Nothing else animates.

## Do's and Don'ts

### Do:
- **Do** keep every surface on the single vellum leaf; divide with ruled lines, the 2px list rule, `3px double` rules, and the chapter diamond.
- **Do** show app screenshots as numbered plates in the double ink frame with an italic caption led by a red small-caps "Plate N".
- **Do** spend red (`#8a2312`) only on numerals, drop caps, labels, the seal and loss, and green (`#264b30`) only on gain and live-feed OK.
- **Do** use Alegreya SC for labels and Grenze Gotisch for headings and initials; set market numerals in lining tabular figures, prose in old-style.
- **Do** keep radius at 0 and make shape through clipping (notched seals, torn leaf) and rules.
- **Do** keep prose within the 34em measure and leave the runic margin gloss decorative (`aria-hidden`, hidden at 980px).
- **Do** gate any new motion on `prefers-reduced-motion: no-preference` and keep it to an ink or blot gesture.

### Don't:
- **Don't** add cards, tinted bands, glass, gradients on text, or a second background colour inside the leaf.
- **Don't** add shadows to inner components; only the leaf casts one.
- **Don't** introduce rounded corners, pill chips, or glyph or emoji icons.
- **Don't** return to a dark game-landing hero over a feature grid; the opening is a titled leaf with a plate.
- **Don't** colour body prose red or use green for anything but gain.
- **Don't** invent claims, testimonials or counts in plate captions or the ledger; show only measured movement.
