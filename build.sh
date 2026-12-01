#!/bin/bash -e
WASMBINDGEN_VERSION=$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/"/, "", $3); print $3; exit }' Cargo.lock)
if [ -z "$WASMBINDGEN_VERSION" ]; then
  echo "Could not read the wasm-bindgen version from Cargo.lock" >&2
  exit 1
fi
OUT=./nodejs/pkg

echo "Running cargo build"
cargo build --locked --lib --release --target wasm32-unknown-unknown --no-default-features --features console_error_panic_hook

if [ -d $OUT ]; then
  echo "Clearing output directory '$OUT'"
  rm -rf $OUT
fi

WASMBINDGEN=wasm-bindgen
if [ "$(wasm-bindgen --version 2>/dev/null || true)" != "wasm-bindgen $WASMBINDGEN_VERSION" ]; then
  echo "Installing wasm-bindgen-cli via cargo"
  TOOL_ROOT="./target/wasm-bindgen-cli/$WASMBINDGEN_VERSION"
  cargo install wasm-bindgen-cli --locked --version "=$WASMBINDGEN_VERSION" --root "$TOOL_ROOT"
  WASMBINDGEN="$TOOL_ROOT/bin/wasm-bindgen"
fi

echo "Generating wasm-bindings"

# add supports for Weak References, see [1].
# TLDR: Structs passed from Rust to JS will be deallocated
# automatically, no need to call `.free` in JS.
#
# [1]: https://rustwasm.github.io/docs/wasm-bindgen/reference/weak-references.html
"$WASMBINDGEN" ./target/wasm32-unknown-unknown/release/panrelease.wasm \
  --out-dir $OUT \
  --target nodejs \
  --typescript \
  --weak-refs

echo "Find your wasm package in $OUT"
