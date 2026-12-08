#!/bin/sh

build_mode="--dev"

if [[ -n $1 ]]; then
  build_mode="--$1"
fi

wasm-pack build $build_mode --target web --no-typescript --out-dir ../demo-web/static --no-gitignore ./demo
rm ./demo-web/static/package.json
