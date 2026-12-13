#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
magick -size 320x160 gradient:'#d9e6f2-#1f4e79' \
  -fill '#f2b134' -draw 'rectangle 30,40 90,150' -draw 'rectangle 130,90 190,150' \
  -fill '#8fbf6f' -draw 'rectangle 230,110 290,150' \
  -strip "$work/segments.png"
cp "$here/figures.tex" "$work/"
(cd "$work" && SOURCE_DATE_EPOCH=0 FORCE_SOURCE_DATE=1 pdflatex -interaction=nonstopmode -halt-on-error figures.tex >/dev/null)
cp "$work/figures.pdf" "$here/figures.pdf"
