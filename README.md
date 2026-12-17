<p align="center">
  <img src="assets/icons/app/linux/exports/hicolor/256x256/apps/io.tangencylabs.solidcraft.png" width="96" height="96" alt="Witness CAD" />
</p>

<h1 align="center">Witness CAD</h1>

<p align="center"><strong>Parametric 3D CAD with a plain, friendly interface.</strong></p>

Draw an outline, pull it up into a part, put parts together, make a picture, then print it or export
it. Every size stays editable: change one and the model follows.

- **Five stages:** Draw, Shape, Assemble, Finish and Make, with a small set of plain-named tools in each.
  **All tools** opens the full toolbar: solids, surfaces, freeform shapes, sheet metal, drawings and more.
- **An assistant in the app:** connect Claude or another agent and ask for changes to the design.
- **Files:** designs are saved as `.wcad`. SolidCraft's `.sc` designs open too. STEP, IGES, STL, 3MF,
  DXF and others go in and out.

## Build

Install Rust and run `cargo run --release -p solidcraft`. More in [docs/building.md](docs/building.md).

## Made from SolidCraft

Witness CAD is a fork of [SolidCraft](https://github.com/tangency-labs/solidcraft), by the SolidCraft
contributors. It is not part of that project or supported by it. The code keeps SolidCraft's names
inside, so its improvements can be merged; [docs/compatibility.md](docs/compatibility.md) lists the names
Witness CAD has of its own. The rest of `docs/` is SolidCraft's documentation.

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. See [NOTICE](NOTICE)
and [ATTRIBUTION.md](ATTRIBUTION.md).
