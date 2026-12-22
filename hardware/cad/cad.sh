#!/usr/bin/env bash
# Rebuilds the printed parts (STEP, STL) and CAD_REPORT.md from ../params.toml. Needs uv.
# `./cad.sh --check` runs the checks and writes nothing.
set -euo pipefail
cd "$(dirname "$0")"
uv run -q --python 3.12 --with cadquery python build.py "$@"
