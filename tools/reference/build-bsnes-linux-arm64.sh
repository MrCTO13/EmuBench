#!/bin/sh
# Rebuild the pinned EmuBench 1 SNES reference core (bsnes, linux-arm64) and check its SHA-256.
#   tools/reference/build-bsnes-linux-arm64.sh [OUTPUT_DIR]
# Needs Docker on an arm64 machine, or with arm64 emulation. DOCKER overrides the docker command.
# EmuBench does not host this core: bsnes includes Sony's SPC700 boot program.
set -eu
SHA256=3a22818f35bc73d8116c579ec54be286d44d73d2769b239d7c18c27000d8b7dc
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
out=${1:-.}
docker=${DOCKER:-docker}
mkdir -p "$out"
core=$out/bsnes_libretro.so
tag=emubench-bsnes-reference:f9344df

$docker build --platform linux/arm64 ${NO_CACHE:+--no-cache} -t "$tag" - < "$here/Dockerfile.bsnes-linux-arm64"
id=$($docker create --platform linux/arm64 "$tag")
trap '$docker rm "$id" >/dev/null' EXIT
$docker cp "$id:/b/bsnes_libretro.so" "$core.new"

if command -v sha256sum >/dev/null 2>&1; then got=$(sha256sum "$core.new"); else got=$(shasum -a 256 "$core.new"); fi
got=${got%% *}
echo "sha256 $got"
if [ "$got" != "$SHA256" ]; then
  rm -f "$core.new"
  echo "Not the pinned reference core (expected $SHA256)" >&2
  exit 1
fi
mv -f "$core.new" "$core"
echo "Pinned reference core: $core"
