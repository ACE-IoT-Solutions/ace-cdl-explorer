#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")/.."
# Match build-wasm.sh's rustup selection on machines with multiple Rust installs.
if command -v rustup >/dev/null 2>&1; then
  cdl_inspect_bin=$(rustup which rustc)
  cdl_inspect_toolchain=$(dirname "$(dirname "$cdl_inspect_bin")")
  PATH="$cdl_inspect_toolchain/bin:$PATH"
  export PATH
  if [ "$(uname)" = Darwin ]; then
    DYLD_LIBRARY_PATH="$cdl_inspect_toolchain/lib${DYLD_LIBRARY_PATH:+:$DYLD_LIBRARY_PATH}"
    export DYLD_LIBRARY_PATH
  fi
fi
wasm-pack build crates/cdl-inspect --target web --out-dir ../../packages/inspector/wasm --no-opt -- --features wasm
node scripts/wrap-inspector-loader.mjs
npm run build -w @ace-iot/cdl-inspector
