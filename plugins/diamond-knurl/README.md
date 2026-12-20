# Diamond Knurl 0.4.0

Experimental SolidCraft plugin for generating real crossed-helical diamond knurl relief on a selected complete cylindrical face.

## Current geometry

The plugin generates a closed annular OBJ sleeve with two crossing helical groove families. Parameters are groove spacing, relief depth, crossing angle, edge margin and overlap into the source cylinder. Mesh complexity is capped at 180,000 vertices.

**Important:** the mesh is inserted as a separate component. It is not fused with the original B-rep and is not a native parametric cut feature. A Boolean/mesh union is required if the final print must be one solid. The first adapter supports one complete analytic 360-degree cylindrical side face per invocation.

## Build

Requires Rust/rustup, Cargo, the wasm32-unknown-unknown target, wasm-tools and solidcraft-cli (SolidCraft 0.67.0+).

```sh
bash scripts/check.sh
bash build.sh
```

The build compiles a WASM component, validates the package with solidcraft-cli, and creates `dist/diamond-knurl-0.4.0.zip`. The archive contains exactly one `plugin.json` and the component `plugin.wasm`.

## Status

Python reference tests and Rust unit tests cover mesh closure/budget and input guards. Runtime selection shape, insertion and GUI workflow remain to be verified against a real SolidCraft 0.67+ design. Do not treat this experimental build as production-ready until CI and host checks pass.
