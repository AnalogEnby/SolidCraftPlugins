# Diamond Knurl 0.4.0

Experimental SolidCraft plugin for generating and inserting real crossed-helical diamond knurl relief on a selected complete external cylindrical face.

## Current geometry

The plugin generates a closed annular OBJ sleeve with two crossing helical groove families. Parameters are groove spacing, relief height, helix angle (each family; the two families cross at twice this angle), edge margin and overlap into the source cylinder. Mesh complexity is capped at 180,000 vertices and a 900 kB OBJ payload, below SolidCraft's 1 MiB per-file write limit. Sampling adapts to fit that limit while keeping at least two samples per groove-wave period. The helix angle is adjusted by at most 2 degrees when needed so the pattern closes at the cylinder seam; incompatible pitch/angle combinations are refused. Coordinates are written to 0.001 mm precision. Combinations that cannot meet the mesh budget are refused with an actionable message.

**Important:** the mesh is inserted as a separate component. Its diamond ridges rise above the original cylinder radius; the valleys meet the original radius, and the inner wall overlaps the source cylinder. It is not fused with the original B-rep and is not a native parametric cut feature. A Boolean/mesh union is required if the final print must be one solid. The first adapter supports one complete analytic 360-degree external cylindrical side face per invocation. It checks the kernel boundary curves for two circular end boundaries to reject partial cylindrical patches, classifies both sides of the picked face to refuse internal bores, and refuses placed assembly occurrences.

## Install

1. Download `diamond-knurl-0.4.0.zip` from the [Diamond Knurl 0.4.0 experimental release](https://github.com/AnalogEnby/SolidCraftPlugins/releases/tag/diamond-knurl-v0.4.0).
2. In SolidCraft 0.67.0 or later, open **File › Plugins…** and choose **Install plugin…**.
3. Select the ZIP and approve the plugin.
4. The **Diamond Knurl — Generate** and **Diamond Knurl — Insert** commands are available in the Plugins menu/ribbon.

## Use

SolidCraft publishes plugin file writes only after the current plugin invocation succeeds. For that reason the workflow deliberately has two commands:

1. Run **Diamond Knurl — Generate** with one selected complete external cylindrical face and the desired parameters. This writes `mesh/diamond-knurl.obj` to the approved plugin folder and reports when it is ready.
2. Run **Diamond Knurl — Insert**. This separate invocation imports the now-published OBJ as a new mesh component.

Do not combine these into one plugin call: `files.write_file` is transactionally published after the call returns, so `file.insert_mesh` cannot read a file generated earlier in that same call.

## Build

Requires Rust/rustup, Cargo, the wasm32-unknown-unknown target and wasm-tools.

```sh
bash scripts/check.sh
bash build.sh
```

The build compiles and validates the WASM component and creates `dist/diamond-knurl-0.4.0.zip`. The archive contains exactly one `plugin.json` and the component `plugin.wasm`.

## Host test

With SolidCraft 0.67.0 or later:

```sh
SOLIDCRAFT_CLI=/path/to/solidcraft-cli bash scripts/cli-test.sh
```

This creates a real hollow cylinder through the SolidCraft CLI, discovers both cylindrical faces from `model.faces`, verifies that the external face produces the granted OBJ file, and verifies that the internal bore is refused instead of receiving a hidden sleeve. It also runs the separate Insert entry against an isolated, pre-seeded valid OBJ fixture and verifies that SolidCraft adds a second mesh body. The host test harness gives every case a fresh session and file folder, so this checks insertion independently; it does not yet prove the two user actions share the same approved folder in a live GUI session. CI runs these host tests as well as the package check.

## Status

Python reference tests and Rust unit tests cover mesh closure/budget and input guards. Runtime selection shape, insertion and GUI workflow remain to be verified against a real SolidCraft 0.67+ design. Do not treat this experimental build as production-ready until CI and host checks pass.
