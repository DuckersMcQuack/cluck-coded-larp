# First-person crosshair

In the first-person view (`first_person`, `F7`), the title shows no reticle, so larp draws its own crosshair in the middle of the screen.

## Settings

F10 → Controls → Camera:

| Row | Values | Variable |
|---|---|---|
| First-person crosshair | `off`, `aiming` (default: while LT or the right mouse button is held), `always` | `LARP_FP_CROSSHAIR` |
| First-person reticle | a file name from the `crosshairs` folder (default: `dashes`) | `LARP_FP_RETICLE` (a name, or its position in the list) |

The reticle row opens a grid of pictures, six to a row. Arrow keys / D-pad move, Enter / A picks, Esc / B leaves. With more crosshairs than fit, the grid scrolls and shows `+N above` / `+N below`.

## The crosshairs folder

Every crosshair is an SVG file in `crosshairs\` next to larp's `bin\`. The `LARP_CROSSHAIRS_DIR` variable can point to another folder.

- **First start:** when the folder holds no `.svg`, larp writes its 19 built-in shapes into it (`dashes.svg`, `dot.svg`, `cross+dot.svg`, …) and reads them back. The same happens if the folder is emptied later.
- **Order:** the built-in names come first, in their usual order; any other files follow, alphabetically. Each is listed under its file name.
- **Changing them:** edit, add or delete files, then press **Refresh list** above the grid (Up from the top row, then Enter), or restart. The folder is read at start and on Refresh only; it is not polled. Your pick is kept by name. A file that was deleted falls back to the first one.
- **Fallback:** if the folder can't be written, or no file in it can be read, the built-in shapes are used.

### Drawing your own

Start from a copy of one of the built-ins. They use `viewBox="-32 -32 64 64"`: (0,0) is the aim, and one unit is one pixel at 1440p.

- **Size:** the `viewBox` (otherwise `width`/`height`, otherwise 0 0 64 64) is fitted so its longer side spans 60 px of a 1440-high output. It scales with the resolution. Its **centre is the aim**, and anything beyond 32 px from it is cut off.
- **Elements read:** `line`, `polyline`, `polygon`, `rect` (corners not rounded), `circle`, `ellipse`, `path` (M L H V C S Q T A Z, absolute and relative; curves become 12 straight pieces, an arc a straight line to its end).
- **Paint read:** `fill`, `stroke` and `stroke-width`, as attributes or in `style="…"`, inherited from `<g>`. Defaults follow SVG (filled, no stroke). `display="none"` and `visibility="hidden"` are skipped.
- **Colours are ignored:** every crosshair is drawn white with a faint dark rim, like the built-ins, so it reads on any background.
- **Not read:** `transform`, gradients, text, masks, filters, `<use>`, CSS classes.
- **Limits:** 64 files, 2000 pieces per file.
- **Errors:** a file that can't be used is skipped, and the log says why (`reticles: <file> not used: …`).

## Linux (Wine / Proton)

Under Wine the overlay's blend pass currently fails to build, so the crosshair is pasted without alpha and shows as a black square. That is fixed separately (overlay blend fallback under Wine); this feature does not depend on it on Windows.
