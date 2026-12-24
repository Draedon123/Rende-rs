#!/bin/sh
# assume we are in the project root...
demo_path="demo-web"

# cd up to the project root if we're in the "scripts" directory
if [[ "$PWD" == */scripts ]]; then
  cd ../
fi

port="8080"

if [[ -n $1 ]]; then
  port=$1
fi

python3 -m http.server -d demo-web --bind 127.0.0.1 $port
