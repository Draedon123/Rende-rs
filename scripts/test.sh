#!/bin/sh

if [[ "$PWD" == */scripts ]]; then
  cd ../
fi

cargo test --lib

cd crates/rende-fs
wasm-pack test --firefox --headless --lib
