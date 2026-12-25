#!/bin/sh
# Renders printable ASCII into 8-bit alpha sheets, one WxH cell per character, top to bottom.
# Usage: data/make-font.sh SourceCodePro-Semibold.otf
set -e
cd "$(dirname "$0")"
sheet() { # name width height point-size baseline
    for c in $(seq 32 126); do
        ch=$(printf "\\$(printf %03o "$c")")
        case $ch in '\'|'%'|'@') ch="\\$ch" ;; esac
        magick -size "$2x$3" xc:black -font "$font" -pointsize "$4" -fill white \
            -annotate "+0+$5" "$ch" -depth 8 gray:-
    done > "$1"
}
font=$1
sheet font-title.gray 21 42 35 32
sheet font-body.gray 12 24 20 18
