#!/bin/sh

build_mode="--dev"

if [[ -n $1 ]]; then
  build_mode="--$1"
fi

# cd up to the project root if we're in the "scripts" directory
if [[ "$PWD" == */scripts ]]; then
  cd ../
fi

rm -rf ./demo_web/static
wasm-pack build $build_mode --target web --no-typescript --out-dir ../demo_web/static --no-gitignore ./demo
rm ./demo_web/static/package.json

rm -rf ./demo_web/assets
cp -r ./demo/assets ./demo_web/assets

if [[ $1 == "release" ]] then
  echo ""
  echo "Minifying generated .js files"

  cd demo_web

  terser_settings="--module"
  pnpm exec terser ./static/demo.js -o ./static/demo.js $terser_settings

  echo "Minified generated .js files"
fi
