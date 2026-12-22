# Reusable CDL inspection and diagrams

This extraction implements the request in `ace-ng-bms/docs/upstream-cdl-packaging-spec.md`.
The explorer consumes the shared package implementations. Diagram and Vue packages are published on npm at version 0.1.2.
The inspector npm wrapper and native crate remain published at version 0.1.0. Public tarball downloads match
the tested release artifacts, and a standalone registry-only consumer passes.
See the [0.1.2 diagram release record](diagram-release-0.1.2.json) and
[0.1.0 inspection release record](inspection-release-0.1.0.json).

| Package | Published version | Responsibility |
| --- | --- | --- |
| `@ace-iot/cdl-diagram` | 0.1.2 | DOM-free graph types, array ports, layout, geometry, router, bridges, symbols, signal presentation |
| `@ace-iot/cdl-diagram-vue` | 0.1.2 | Vue 3 read-only viewer and shared node, symbol and wire rendering |
| `@ace-iot/cdl-inspector` | 0.1.0 | Independent asynchronous inspection WASM instances, loader, WASM and declarations |
| `cdl-inspect` | 0.1.0 | Native/WASM inspection, authoritative catalog and editor projection |

The native crate depends on the published CDL 0.2.0 model/CXF/compat/blocks family.
It does not depend on `cdl-exec`, building simulation, Arrow, scenario history or
application stores. `cdl-exec` is a **test-only** dependency: the existing catalog
preset tests compile and step every creatable elementary template. Inspection
constructs elementary kernels to obtain actual selected defaults and configuration
support; it never steps them. `ace-cdl-wasm` uses the extracted catalog/projection.
No runtime upgrade is required in a host using a separate inspection WASM module.

## Build and vendor

Node 22+, Rust 1.85+ for native builds; the WASM wrapper uses the current locked
wasm-bindgen toolchain. Install `wasm32-unknown-unknown` and `wasm-pack` as for the
explorer. Native and `wasm32-unknown-unknown` are supported targets.

```sh
npm ci
npm run build:packages
npm run build:inspector
npm run test:packages
npm run check:inspector
npm run check:consumer
cargo test -p cdl-inspect
cargo package -p cdl-inspect

# Tarballs contain compiled ESM, declarations, source, notices and browser assets.
npm pack ./packages/diagram
npm pack ./packages/diagram-vue
npm pack ./packages/inspector
```

Install the published packages directly:

```sh
npm install --save-exact @ace-iot/cdl-diagram@0.1.2 @ace-iot/cdl-diagram-vue@0.1.2 @ace-iot/cdl-inspector@0.1.0
```

For vendoring, install all three release tarballs together. `check:consumer`
tests that path in a temporary directory outside the repository. After publishing,
`npm run check:npm-release -- docs/diagram-release-0.1.2.json` verifies
unauthenticated registry downloads against the
release checksums; `npm run check:registry-consumer` installs from registry package
coordinates and tests the production viewer and worker WASM. No sibling checkout,
npm path override, source alias or CDN is required by the installed app.

The root npm workspace owns `package-lock.json`. Run `npm ci` at the repository
root; build shared packages before running web scripts directly. `npm run dev`
at the root builds them and starts the explorer. During package development,
rebuild `npm run build:packages` after editing shared source.

## Public API

```ts
import { createInspector } from '@ace-iot/cdl-inspector'
import { buildDiagram } from '@ace-iot/cdl-diagram'

const inspector = await createInspector() // packaged local WASM asset
// Also accepts URL, URL string, Response, BufferSource, or WebAssembly.Module.
const result = inspector.inspectCxf(exactCxfSource)
if (result.ok) {
  const scene = buildDiagram(result.model, {
    scopePath: [], // local composite names, excluding root
    savedPositions: { gain: { x: 60, y: 80 } },
  })
}
```

`inspectCxf` is synchronous after initialization; hosts may run it in a worker.
Each `createInspector` call owns independent WASM memory and glue state, including
concurrent calls with a shared precompiled `WebAssembly.Module`. No global
controller or singleton inspector is initialized. Errors in the CXF document
return `{ok:false, diagnostics}`; asset/network/compilation failures reject the
initializer. Hosts should handle those separately.

`result.model` is the existing Rust-produced explorer graph, suitable for
`buildDiagram`. `result.instances` retains canonical declarations, assignments,
metadata, class IDs, exact path segments, connectors, wires and original CXF
node IDs. Declarations preserve expressions. `effectiveParameters` contains values
actually selected by the registered builder, separately from declared defaults.
It is not an arbitrary expression evaluator or proof that a composite executes.
`recognized` means recognized by the elementary registry; `inspectable` means the
canonical class exists; `executableElementary` reports builder support for that
instance configuration. Composite executability is intentionally not inferred.

A declared but unsupported class stays visible with a fallback symbol and a
warning. A reference to an absent class, malformed document, recursive class or
unsupported JSON-LD context returns structured diagnostics instead of silently
dropping structure. Structural validation warnings accompany a usable model.
No remote JSON-LD contexts are fetched. Source node IDs are added to a private
JSON copy as `ace:sourceId` metadata before canonical parsing; this does not
change the host's exact source string. Do not replace bound intent or hashes
with any reserialized projection.

### Identity and runtime values

Instance IDs are `JSON.stringify([rootName, ...childNames])`. Connector IDs append
the complete connector name as one additional segment. They are unambiguous even
when names share suffixes. Use the exact ID as the selection/telemetry key;
never suffix-match. Scene edges use `<scope ID>/connection/<declaration index>`;
source and target connector IDs are explicit. Original CXF IDs are separate
`sourceId` fields; omitted source IDs are `null`, never invented. Connections
retain canonical endpoint declarations and wire metadata.

`runtimePathConvention: 'cdl-exec-dot-v1'` maps segments to the exact root-inclusive
dot path used by CDL 0.1.2/0.2.0 runtime signals. Each connector exposes
`runtimePath`; ambiguous dot-containing names produce `null` and a diagnostic.
`resolvedDimensions` comes from the Rust parameter resolver. Array elements up to
256 entries expose exact IDs and paths in `elements`, using one-based row-major
subscripts, e.g. `root.matrix.u[1,2]`. For larger arrays derive names from the
resolved extents with the same convention; unresolved dimensions produce a
diagnostic. Inspection path compatibility does not imply checkpoint compatibility
or controller behavior equivalence. The host must verify signal availability in
its selected runtime and handle missing values.

### Geometry

Coordinates are CSS pixels. `geometryVersion: 'explorer-1'` preserves the explorer's
layout/routing conventions. Routing follows source connection declaration order;
array expansion retains aggregate ports followed by one-based row-major elements.
The existing track-sharing cutoff of 60 connections and obstacle fallbacks remain.
The router's coordinate comparison tolerance is exported as `geometryTolerance`
(0.5 pixels); scene repeatability tests use exact equality on the same engine.

Saved positions use root-relative dot-separated block paths (the existing explorer
persistence convention). Scope paths and selection IDs are separate segment arrays
and IDs. Supply positions only for names representable by that persistence
convention. Missing positions use `layoutFor`; nonfinite positions throw a useful
error. No telemetry, wall clock or viewport measurement participates in geometry.
The builder never mutates the model, options or saved positions. The returned scene
references original block metadata; hosts should treat it as read-only.

`scopePath` opens an entire root or nested function. `focusedInstanceId` includes a
selected block and its immediate connected neighbors; `omittedConnections` reports
connections outside the focused view. Full-model identities remain unchanged.
Port anchors, boxes, routed points/paths, bridge positions, boundary terminals and
canvas extent are returned together. Direct root-to-root wires remain visible.

The package root exports `Block`, `Connector`, `DiagramScene`, `DiagramOptions`,
`buildDiagram`, `layoutFor`, `edgeEndpoints`, `expandedConnectors`, router helpers,
`symbolForType`, `blockSymbolRevision`, unit/presentation helpers and telemetry types.
Symbols are the pinned trusted generated Buildings graphics, with existing aliases
and composite/unknown fallbacks. No model string is inserted as HTML.
Subpaths used by explorer compatibility shims are migration APIs; prefer root
exports for new consumers. Editor commands, migrations, palettes and persistence
remain application-owned.

## Vue viewer

```vue
<script setup lang="ts">
import { CdlDiagram } from '@ace-iot/cdl-diagram-vue'
import '@ace-iot/cdl-diagram-vue/style.css'
</script>
<template>
  <CdlDiagram :scene="scene" :selection="selectedId" :values="samples"
    @select="selectedId = $event" @navigate="openComposite" @back="openParent">
    <template #details="{ selection }">{{ selection }}</template>
  </CdlDiagram>
</template>
```

The host owns scope and selection. Navigation emits the stable instance ID; parse
its JSON path and omit the root segment when updating `scopePath`. The `back`
event opens the parent scope. `fit()` is also exposed by the component ref. The
viewer supports scroll/pointer panning, fit, zoom buttons, Ctrl-wheel zoom and
Enter/Space selection of focused nodes; port buttons emit connector IDs. Toolbar
and details slots allow host-owned panels.

Samples are `{value, quality, timestamp}` records keyed by exact connector ID.
Values support numbers, Booleans, strings and nested arrays. Zero/false are shown;
missing values show an em dash; stale values remain visible with reduced opacity.
The host supplies logical timestamps/quality; there are no wall-clock staleness
heuristics. Value changes do not invoke the geometry builder or reset the camera
or controlled selection. Unmount the viewer to discard its camera explicitly.

Scoped styles do not reset the host page, download fonts or use application stores.
Set `--cdl-background`, `--cdl-surface`, `--cdl-text`, `--cdl-muted`, `--cdl-border`,
`--cdl-accent`, and `--cdl-height` on the component (inline style or a host class).
The default palette is dark; the example demonstrates light theme overrides.
The `color` callback themes signal wire colors. `BlockSymbol`, `CdlNode` and
`WireLayer` are also exported for the explorer's editor slots. There is no animation
or continuous layout loop; reduced motion is honored.

## Bundlers, workers and CSP

The ESM loader and `.wasm` are packaged together. Vite resolves the static
`new URL(..., import.meta.url)` WASM asset in both the main module and module
workers. `examples/diagram-consumer` contains the complete worker integration,
theme switching, live values, selection and navigation handlers. Keep the original
CXF in the host if downloads or provenance are required.

Serve `.wasm` as `application/wasm` for streaming compilation (the generated loader
also supports byte compilation). CSP must permit the local worker script and WASM
compilation, typically `worker-src 'self'` and `script-src 'self' 'wasm-unsafe-eval'`,
plus the host's local asset fetch policy. The loader uses no eval, blobs, remote
scripts or runtime CDN. The library performs no controller execution.

## Compatibility and release policy

| Input/consumer | Inspection 0.1.0 / diagrams 0.1.2 |
| --- | --- |
| BMS 0.1.2-generated compacted CXF AHU + VAV 01/02/03 | Tested; canonical metadata and native/WASM output agree; zero diagnostics on captured fixtures |
| Current Rust 0.2.0 canonical CXF, typed/array connectors and parameter expressions | Supported by the same parser/projection as explorer |
| Arbitrary JSON-LD or remote/redefined context | Canonical parser rejects unsupported forms with diagnostics |
| Runtime signal path | `cdl-exec-dot-v1`; explicit root-inclusive paths and unresolved-mapping warnings |
| Inspector output schema | 1; host branches on `ok` and schema version |
| Automatic geometry | `explorer-1`; 0.5px router tolerance |
| Execution/checkpoints | Separate host/runtime qualification; not provided by viewer |

This is an initial pre-1.0 API. Patch releases preserve public signatures and
geometry conventions; changes to the output schema, identity conventions or
automatic geometry require a minor release and an explicit geometry/schema version
change plus release notes. Source files not exported by a package are internal.
Source attribution and upstream terms are distributed in `LICENSE`,
`THIRD_PARTY_NOTICES.md` and `licenses/`. `blockSymbolRevision` identifies the pinned
icon source. Each npm prepack writes `release.json` with source commit, dirty flag,
versions, geometry/schema/path convention and symbol revision. Release builds must
come from a clean committed checkout. Cargo supplies `.cargo_vcs_info.json`.

Publish the native crate and npm tarballs only after the checks below pass. The
new inspection crate has its own 0.1.0 lifecycle; it does not change the existing
runtime family release tags or force execution consumers to upgrade. Registry
commands are ordinary `cargo publish -p cdl-inspect` and `npm publish <tarball>`
(diagram first, then Vue and inspector). The native crate was published and verified from a clean registry-only consumer.
The three npm tarballs are attached to the
[GitHub release](https://github.com/ACE-IoT-Solutions/ace-cdl-explorer/releases/tag/cdl-inspect-v0.1.0)
with checksums. All three are also published on npm; unauthenticated downloads
and a clean registry-only production consumer have been verified.

## Diagram and Vue 0.1.2 loopover corrections

Loopovers mask only the vertical carrier, keeping the horizontal signal visible
through each crossing. A narrow outline separates the bump from the wire passing
under it. Shared-source branches use the same gap, and each diagram instance owns
its SVG mask IDs. Bumps retain their source identity and honor host signal colors.
Browser pixel tests cover nearby crossings, overlapping branches, custom colors
and multiple diagrams; the standalone production consumer checks the packaged viewer.
The core scene adds source identity to bridge metadata; routing coordinates and
geometry/schema versions remain unchanged. Inspectors remain at 0.1.0.
The [0.1.2 GitHub release](https://github.com/ACE-IoT-Solutions/ace-cdl-explorer/releases/tag/cdl-diagram-v0.1.2)
includes both vendoring tarballs and checksums. Public registry verification and
production consumer evidence are recorded in [the release record](diagram-release-0.1.2.json).

## Diagram and Vue 0.1.1 corrections

The shared viewer suppresses browser text selection inside its pan viewport and
prevents the native selection gesture when panning starts. Wire bridges retain
the vertical wire's identity, color and opacity instead of borrowing the crossed
horizontal wire's color. Browser consumer checks exercise both regressions.
These corrections are published in diagram and Vue 0.1.1. The
[GitHub patch release](https://github.com/ACE-IoT-Solutions/ace-cdl-explorer/releases/tag/cdl-diagram-v0.1.1)
includes the two vendoring tarballs and checksums;
[registry consumer evidence](diagram-registry-consumer-0.1.1.json) verifies the
production browser behavior. Inspectors remain at 0.1.0.

## Acceptance evidence

- Existing graph suite: 224 tests passed through package imports, including layout,
  array ports, units and obstacle routing. Browser symbol/port geometry and array
  execution checks: three tests passed.
- Native inspection fixtures compare every instance, parameter binding/declaration,
  port direction/type/path and connection count with the authoritative Rust model.
  Source provenance is in `crates/cdl-inspect/tests/fixtures/bms/manifest.json`;
  it retains function IDs and bound-content hashes. The sibling checkout had no
  source commit, so the original scenario SHA-256 identifies the snapshot.
- `check:inspector` compares complete native/WASM JSON for all four functions and
  malformed inputs, verifies independent callers, deterministic finite scenes and
  telemetry formatting without geometry changes. Timings/hardware and WASM raw/
  gzip sizes are in [inspection-evidence.json](inspection-evidence.json).
- `check:consumer` installs the actual tarballs outside the monorepo, builds Vite
  production assets and exercises worker WASM, keyboard selection, telemetry,
  stable camera/paths, themes, narrow viewport and reduced motion. Tarball raw/
  packed sizes and Chromium measurements are in
  [consumer-evidence.json](consumer-evidence.json). The telemetry browser timing
  includes Playwright clicks/paint; it is not a pure rendering benchmark. Node
  timings are single-run observations, not statistical performance guarantees.
- The published npm packages passed `check:registry-consumer`;
  [registry-consumer-evidence.json](registry-consumer-evidence.json) records the
  browser result and registry integrity hashes.
- The native crate archive also passed `cargo package` verification using the
  published CDL 0.2.0 registry dependencies.
- Before registry release, repeat checks from a clean checkout and record the release commit/tag
  and final artifact metadata. Broader assistive-technology review and a statistically
  sampled cold-browser performance study remain release follow-up work.
