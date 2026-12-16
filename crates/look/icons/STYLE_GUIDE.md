# Witness icon style

Thin line drawings, like the Witness 3D app's. The dark line is what is already there; the orange
accent is what the tool acts on or makes.

## Measurements

- `viewBox="0 0 64 64"`, no width or height. Think on a 24 unit grid (one unit is 2.667).
- One line weight: **4**, round caps and joins. `small/` variants, used at 24 px and below, have
  fewer lines at **5.6**.
- Keep the drawing inside 3 to 61, strokes included, and centred by eye.
- Dashes are `6 6.5`. Single points are filled circles of radius 3 to 4.

## Colour

SVGs name colour roles by these source values; the theme decides what they look like.

| Paint | Role | Use |
|---|---|---|
| `currentColor` | line | What is already there |
| `#236ead` | active-3 | The result, the action, the part picked |
| `#b9ddf8` | active-1 | A pale fill where the result is a filled area (a weld, the bin) |
| `#328bd3` | active-2 | A small solid mark in the accent |
| `#6f879c` | guide | Dashed helper lines that are not the result |
| `#34465b` | ink | A detail over a pale fill |

`flat/` icons (bars, navigation, preferences) have one colour: `currentColor` only. Sketch,
constraint, surface and mesh tools get their own accent from `aliases.toml` and the palette, never
from the SVG.

## Drawing

- One idea: a base shape and one cue. Remove a line before adding one.
- Solids are the open cube `M4 8l8-4 8 4v9l-8 4-8-4z` with its three inner edges; a plane is a flat
  parallelogram; welds and joints are cut through.
- A family keeps its base and changes the cue (the constraints, the groove welds, the gusset sides).
- Arrow heads are two strokes of about 2.5 units at 45 degrees.
- No text, gradients, shadows or bitmaps.

## SVG subset

`path`, `circle`, `g`, `defs`, `clipPath`, `mask`, `title`. Paths use absolute M, L, C, Q, A and Z.
No transforms, styles or classes. `cargo xtask icons` checks it.
