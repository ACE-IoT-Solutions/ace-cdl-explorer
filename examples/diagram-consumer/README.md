# Standalone consumer

The example uses only the three npm package APIs. The checked-in AHU fixture is a
projection of the BMS fixture identified in the native fixture provenance manifest.

Before publication, run `npm run check:consumer` at the workspace root: it packs
and installs the actual packages in a temporary standalone copy, builds this app,
and checks production worker WASM and the viewer in Chromium.

After publication, `npm install && npm run dev` in this directory works with the
registry versions. The Load nested example button opens a small canonical composite fixture;
Open composite and Back demonstrate navigation. Replace either fixture to explore
other canonical CXF models. No source-tree imports are required.
