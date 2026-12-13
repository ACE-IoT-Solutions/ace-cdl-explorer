# ACE CDL Explorer

**[Open the published CDL Explorer](https://ace-iot-solutions.github.io/ace-cdl-explorer/)**

[![Rust runtime tests](https://github.com/ACE-IoT-Solutions/ace-cdl-explorer/actions/workflows/runtime-checks.yml/badge.svg?branch=main)](https://github.com/ACE-IoT-Solutions/ace-cdl-explorer/actions/workflows/runtime-checks.yml)
[![CXF structure checks](https://github.com/ACE-IoT-Solutions/ace-cdl-explorer/actions/workflows/cxf-checks.yml/badge.svg?branch=main)](https://github.com/ACE-IoT-Solutions/ace-cdl-explorer/actions/workflows/cxf-checks.yml)
[![OBC time-series verification](https://github.com/ACE-IoT-Solutions/ace-cdl-explorer/actions/workflows/obc-verification.yml/badge.svg?branch=main)](https://github.com/ACE-IoT-Solutions/ace-cdl-explorer/actions/workflows/obc-verification.yml)
[![GitHub Pages](https://github.com/ACE-IoT-Solutions/ace-cdl-explorer/actions/workflows/pages.yml/badge.svg?branch=main)](https://github.com/ACE-IoT-Solutions/ace-cdl-explorer/actions/workflows/pages.yml)

A static Vue portal for learning and editing simplified CDL controls, with a Rust/WebAssembly runtime for closed-loop browser simulation. The default example is a synthetic four-pipe building with two AHUs, ten VAV zones, and a shared chiller, boiler, and reversible heat pump plant.

The example picker also includes a G36-style control graph for the same building. Editable CDL covers zone occupancy and group modes, VAV airflow and reheat loops, AHU ventilation and economizer control, sampled air and water resets, and hybrid plant dispatch. It includes a partial 2024 outdoor-air pollution sequence with independent AHU limits and operator Off/On/Auto selection. Selected branches are checked against pinned OpenBuildingControl traces; full G36-2024 conformance is still open. The simulation page compares completed runs from this browser; run both conventional and G36-style controls to compare their measured totals. See [model scope and limits](docs/runtime-and-model.md) and the [G36 implementation scope](docs/g36-implementation.md).

The simulation scenario can inject timed equipment outages, sensor biases, and stuck or leaking actuators. Raw Brick measurements feed editable G36 CDL commands and alarms. Physical startup and valve-travel times affect delivered air and water energy, while measured feedback returns to the controls on the next step. An optional joint heat-pump performance grid can supply equipment capacity and COP; its default curves remain illustrative.

Reusable diagrams and read-only inspection are available as independent npm/Rust packages; see [package APIs, vendoring and release checks](docs/reusable-packages.md).

## Run locally

Requirements: Rust with `wasm32-unknown-unknown`, `wasm-pack`, and Node 22 or later.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
sh scripts/build-wasm.sh
sh scripts/generate-web.sh
npm ci
npm run dev
```

Open the Vite URL. The simulation and editor run locally in your browser; no server API or account is needed.

## Verify and build

```sh
cargo test --workspace --all-features --release
python -m pip install -r verification/requirements.txt
python scripts/verify-obc.py
python scripts/check-native-funnel.py
sh scripts/build-wasm.sh
node scripts/smoke-wasm.mjs
sh scripts/generate-web.sh --check
npm ci
npm run build:packages
cd web
npm run test:cxf
npm run build
npm exec -- playwright install chromium
npm run test:browser
CDL_BROWSER_ANNUAL=1 npm run test:browser -- --grep "G36 full-year"
```

The frontend catalog, palette, scenario/row types and diagnostics are generated from Rust. After changing those contracts, rebuild wasm and run `sh scripts/generate-web.sh`; CI and `npm run build` reject stale generated files. Saved project exports from the original UI and a full-year Chromium comparison cover browser compatibility.

The [OBC time-series verification](verification/README.md) compares selected Rust traces with pinned reference trends. `npm run build` runs the graph tests and TypeScript check before Vite builds the site. Generated `target`, `web/src/wasm`, `web/dist`, and `verification/results` directories are ignored by Git and can be rebuilt.

`web/dist` is the complete GitHub Pages artifact. The Pages workflow builds and deploys it on pushes to `main`. Enable GitHub Pages with **GitHub Actions** as the source in repository settings.

The Pages workflow adds Google Tag Manager only when the repository Actions secret `GTM_CONTAINER_ID` is set to a valid `GTM-...` container ID. The secret is absent from forks, so their builds omit the tag. Local Vite builds also omit it unless `scripts/inject-gtm.mjs` is run explicitly against the build artifact.

## What the project supports

- The editor imports and exports the simplified block JSON used in [`python-cdl`](https://github.com/ACE-IoT-Solutions/python-cdl), including its shipped examples. ACE projects wrap a graph and scenario in a [versioned JSON file](web/public/schemas/project-v1.json) and autosave in browser storage.
- The primer shows live excerpts of the bundled VAV graph using the editor's block, port, and connection styling. Change zone temperature, cooling setpoint, or demand gain to see the values move through the blocks.
- The Rust runtime implements the named elementary blocks used by the examples, safe arithmetic equations, typed wiring, composite execution, and stateful controls. The default building exposes nested VAV, AHU, and plant control graphs; select a composite and open it to edit its internal blocks. See [runtime and model notes](docs/runtime-and-model.md) for supported behavior and limits.
- Hover or focus a block to see its function and input/output ports; tap its information button on touch screens. Select a block to edit its notes, which appear in the tooltip and are saved with the project. The building example includes notes throughout its nested control graphs. Use the canvas toolbar to zoom from 50% to 200%.
- Drag empty canvas space to pan the graph. Edge arrows appear when more blocks are outside the view and can also move the canvas; scrollbars stay hidden. New graphs place sources and constants at the left, then use dependency depth for calculation columns; output point cards attach beside their producing blocks. Use **Arrange** to apply that layout after moving blocks.
- Top-level example connections cross the boundary between CDL controls and the building simulation. The editor shows these as IN/OUT terminals with point names on hover; open a composite to follow its internal block-to-block wires.
- The bundled weather dataset has 35,040 quarter-hour temperature and relative-humidity samples for 2025. Simulation timesteps can be 15 seconds, 30 seconds, 1 minute, 5 minutes, or 15 minutes. Weather is held during each 15-minute interval; controls, thermal physics, and energy totals update at the internal timestep aligned to sampled CDL periods and timed CDL transitions. The stock G36 graph uses 15-second internal steps because it contains 15-second AHU transitions. Full-year chart rows are recorded every 15 minutes.
- G36-style AHUs offer editable dry-bulb, fixed enthalpy, and differential enthalpy economizer high-limit choices. The latter compares raw outdoor and return-air enthalpy; return humidity follows modeled zone moisture or an explicit fixed scenario override. Cooling-coil energy now includes condensate latent heat; zone-surface condensation remains simplified.
- Recorded simulation results use Apache Arrow IPC between Rust/Wasm, the Web Worker, and Vue. The browser stores typed Arrow columns and reads only the rows needed for plots or CSV export; graph trace columns are captured at the 15-minute chart interval.
- The comparison saves the latest 12 completed run summaries in this browser, including control label, completion time, elapsed run time, effective timestep, electricity, boiler fuel, present-zone comfort exceedance, and all-zone comfort-band exceedance. The current-run summary shows those same four totals; cancelled runs are excluded. Clear past runs removes saved comparisons from this browser without changing the loaded controls or current simulation data.
- The building simulation compiles editable CDL controls to indexed numeric slots once per run. An ignored Rust benchmark compares this path with the compatibility executor: `cargo test -p cdl-exec --all-features --release g36_matches_the_original_compiled_engine_with_no_more_than_five_percent_overhead -- --ignored --nocapture`.
- Simulation can trace multiple graph inputs, outputs, internal block outputs, connections, and physical process variables at each recorded 15-minute chart point. Add signals, then run the model; plots group signals by unit and include labeled y-axes. Drag across a signal plot to zoom; Shift+drag or turn on Pan charts to pan it. Drag a standard trend to pan. Date, zoom, earlier/later, and Full year controls keep all charts on the same time range and stay visible while scrolling through results.
- Example graph inputs and outputs carry Brick-aligned `brick_class` metadata. Modeled and normalized values use generic `brick:Point` rather than a physical sensor class. Connector IDs stay stable so saved projects still run. The primer and editor show Brick point cards separately from CDL calculation blocks, with orthogonal wires. The glossary at `#glossary` covers every supported runtime block type.
- Both four-pipe examples include a separate Brick/RealEstateCore building model: ten `rec:Room` spaces each belong to a `brick:HVAC_Zone`, and two AHUs feed the corresponding VAVs and zones. The editor shows this mapping above the control graph and exports it as Brick JSON-LD. Each synthetic HVAC zone represents one room; room dimensions and floor locations are unspecified.
- Fan speed limits delivered airflow, and actual supply-air temperature and normalized duct pressure feed back to the controls. Editable AHU CDL blocks command heating and cooling coil valves from measured temperatures. The plant graph commands hot/chilled loop pumps and source production from measured supply-water temperatures; the Rust model stores energy in mixed water volumes, limits delivered heat by flow and temperature difference, and reports return temperatures. VAV airflow requests drive the fan separately from pressure-affected flow estimates. Run metrics and energy use are calculated from these connected flows; [model notes](docs/runtime-and-model.md) list the remaining simplifications.
- Pages use URL hashes (`#primer`, `#editor`, `#simulation`, `#glossary`, `#quiz`) so refresh, direct links, and browser history keep the current page on GitHub Pages.
- Styles and two components are vendored from the neighboring `ace-visual-system` repository so public builds do not require access to a private package.

To regenerate the synthetic dataset after changing the model:

```sh
python3 scripts/generate_examples.py
python3 scripts/generate_g36_sample.py
```

The physical model is intentionally simplified for control exploration and is not a design or energy compliance tool.

## Native controller tools

`cargo run -p cdl-cli --bin cdl -- --help` exposes validation, JSON/CXF conversion,
CSV replay, pinned verification suites and the block catalog without a browser.
See [CLI usage](crates/cdl-cli/README.md) and the [version 2 suite format](verification/README-suite-v2.md).
Publication archives are tested independently, including CLI installation. See
[release checks](docs/crate-releases.md) and the [optional Python bindings decision](docs/python-bindings-demand.md).
Version 0.1.2 covers eight packages, including the native `ace-building-sim` plant.
Install the native CLI with `cargo install cdl-cli --version 0.1.2 --locked`.
The [controller state and plant API guide](docs/controller-state-and-plant-api.md)
covers serialized checkpoints, bumpless PI/PID initialization and independent plant stepping.

Original project code is [MIT licensed](LICENSE). [Third-party notices](THIRD_PARTY_NOTICES.md)
retain the complete terms for bundled and source-derived upstream material.

## CDL competency quiz

The Quiz tab draws 15 distinct questions from a 50-question bank focused on
ANSI/ASHRAE Standard 231 language and elementary-block semantics. I/O remains abstract
and typed; Brick and ASHRAE 223 are not required I/O models. App APIs, weather,
checkpoints and implementation-specific limits are excluded. It prioritizes
never-attempted questions, then missed answers, and fills remaining slots with prior
correct answers only after those pools run out. Each submitted answer and the current
round are stored under `ace-cdl-quiz-v1` in browser local storage. A missed review
answer becomes eligible for practice again. Reset clears quiz progress only.

Review all prompts, four answer choices, correct answers and explanations in the
[HTML table](docs/quiz-question-review.html) or [CSV table](docs/quiz-question-review.csv).
All questions are pending manual review against the published standard. References
distinguish ASHRAE resources, public OBC language clarifications, shared Modelica
syntax and the ASHRAE-pinned Buildings 12.1.0 block definitions. OBC section numbers
are not published Standard 231 clauses. The full published text was not accessed;
see [source retrieval details](docs/quiz-source-audit.json). The source is
`web/src/data/cdlQuizQuestions.json`; increment a question's revision when changing
its meaning or correct answer so saved progress is invalidated for that item.
Run `python3 scripts/generate-quiz-review.py` after edits. Save annotated review
copies separately, since regeneration replaces these tables. Build checks detect
review-table drift. Run `npm --prefix web run test:quiz` for selection/persistence
tests. The practice bank is published with source references for ongoing clause review.

### Learning records and social sharing

The quiz adopts BACnet Studio’s email/consent workflow, Google Sheets receiver,
optional Pipedrive contact/note sync, result delivery/retry status, and copyable
score and full-bank mastery badges. The quiz remains 15 questions from 50.
Learning progress remains per-browser. Mastery badges count questions answered
correctly at least once at their current revision; missed review answers still
return to practice. Changing email starts a fresh round when participant identity
differs, and never relabels a completed round. Reset quiz progress retains the
separately stored participant; **Change email** forgets that email and requests
consent again.

`web/public/quiz.html` provides crawlable Open Graph/Twitter metadata and redirects
to `#quiz`. Shared text and generated 1200×627 PNGs contain only public scores and
the quiz link, never email. Regenerate the static social preview after editing its
SVG with `npm --prefix web run generate:quiz-social` (requires Playwright Chromium).

Remote collection is disabled for local builds, forks and builds without a valid
endpoint. The production Pages build reads the `QUIZ_RESULTS_ENDPOINT` repository
secret, matching the source app’s canonical-CI restriction. Consent given to a
local-only build must be renewed before collection is enabled. No Google Sheet or
Apps Script deployment has been configured by these source changes. Follow
[integration setup](integrations/google-apps-script/README.md) to configure the
CDL receiver and optional Pipedrive properties. The receiver is adapted for 15
CDL letter answers and cannot replace the BACnet 35-question receiver unchanged.

The browser’s no-CORS response cannot acknowledge successful Sheet storage; its
status says **submitted for processing**. Tests mock requests and Sheet/Pipedrive
services; they do not create real learning records or contacts.
