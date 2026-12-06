#!/usr/bin/env bash
# Usage: ./apply_version.sh 3132
# Writes copies of every NN-*.fs with the literal VERSION replaced by the given Onshape
# FeatureScript version into ./ready/ (header `FeatureScript N;` and `version : "N.0"`).
set -euo pipefail
[ $# -eq 1 ] && [[ "$1" =~ ^[0-9]+$ ]] || { echo "usage: $0 <integer version, e.g. 3132>" >&2; exit 2; }
cd "$(dirname "$0")"
mkdir -p ready
rm -f ready/*.fs
for f in [0-9][0-9]-*.fs; do
  sed "s/VERSION/$1/g" "$f" > "ready/$f"
done
echo "wrote $(ls ready/*.fs | wc -l) files to $(pwd)/ready (version $1)"
