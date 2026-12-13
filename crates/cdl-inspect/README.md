# cdl-inspect

Read-only model inspection using the CDL Rust parser, class registry, catalog and
editor projection. `inspect_cxf` is the native API; `inspect_cxf_json` exposes the
same operation to browsers with the `wasm` feature. Rust 1.85+, edition 2021;
supported build targets are native and `wasm32-unknown-unknown`.

No executor, physics, Arrow or history dependencies. `cdl-blocks` is required to
resolve actual builder defaults and report configuration support; kernels are
constructed for metadata but never stepped. The catalog and CXF projection are
also consumed by `ace-cdl-wasm` so there is one maintained implementation.

See `docs/reusable-packages.md` in the source repository for the view schema,
identity/path conventions, compatibility and acceptance evidence.
