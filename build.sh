#!/bin/sh
# Butuh Docker. Hasil: out/nonos.img
set -eu
cd "$(dirname "$0")"
docker run --rm -v "$PWD:/src" alpine:3.25 sh /src/build/build-image.sh
