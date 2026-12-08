#!/bin/sh

build_mode="--dev"

if [[ -n $1 ]]; then
  build_mode="--$1"
fi

rm -rf ./demo-web/static
wasm-pack build $build_mode --target web --no-typescript --out-dir ../demo-web/static --no-gitignore ./demo
rm ./demo-web/static/package.json

if [[ $1 == "release" ]] then
  echo ""
  echo "Minifying generated .js files"

  cd demo-web

  terser_settings="--module"
  pnpm exec terser ./static/demo.js -o ./static/demo.js $terser_settings

  echo "Minified generated .js files"
fi
