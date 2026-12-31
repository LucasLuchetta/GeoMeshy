#!/bin/sh
# Old and new, move by move: compare.sh ORIGINAL.mp4 FRAMES_DIR OUT_PREFIX
# FRAMES_DIR comes from: geomeshy film takes.rhai -o FRAMES_DIR
# Writes OUT_PREFIX_alternado.mp4 (original, then ours) and OUT_PREFIX_dividido.mp4 (both at once), with the sound of the original.
set -e
src=$1 frames=$2 out=$3
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
q="-c:v libx264 -preset ${PRESET:-medium} -crf 16 -pix_fmt yuv420p -c:a aac -ar 48000 -ac 2"
tag() { echo "drawtext=text='$1':fontsize=${2:-40}:fontcolor=white:borderw=3:bordercolor=black@0.7:x=40:y=36"; }
start=0; n=0
# Second in the original, seconds, name of the move.
while read -r at long name; do
  n=$((n + 1)); from=$(echo "$start*24/1" | bc); start=$(echo "$start+$long" | bc)
  old="crop=1306:555:0:117,scale=1920:816:flags=lanczos,fps=24,setsar=1"
  new="-framerate 24 -start_number $(printf %.0f "$from") -t $long -i $frames/%05d.png"
  ffmpeg -nostdin -v error -y -ss "$at" -t "$long" -i "$src" -vf "$old,$(tag "ORIGINAL  $name")" $q "$tmp/${n}a.mp4"
  ffmpeg -nostdin -v error -y $new -ss "$at" -t "$long" -i "$src" -map 0:v -map 1:a -vf "scale=1920:816,setsar=1,$(tag "GEOMESHY  $name")" $q -t "$long" "$tmp/${n}b.mp4"
  ffmpeg -nostdin -v error -y -ss "$at" -t "$long" -i "$src" $new -filter_complex "[0:v]$old,scale=1270:540,$(tag ORIGINAL 28)[a];[1:v]scale=1270:540,setsar=1,$(tag GEOMESHY 28)[b];[a][b]vstack,pad=1920:1080:(ow-iw)/2:0[v]" -map "[v]" -map 0:a $q -t "$long" "$tmp/${n}c.mp4"
  printf "file '%s'\nfile '%s'\n" "$tmp/${n}a.mp4" "$tmp/${n}b.mp4" >> "$tmp/ab"; echo "file '$tmp/${n}c.mp4'" >> "$tmp/c"
done <<L
13.20 2.6 caixote e corrida em chamas
17.40 2.6 congelado
23.55 2.2 cordilheira de gelo
25.25 2.2 voadora
L
ffmpeg -nostdin -v error -y -f concat -safe 0 -i "$tmp/ab" -c copy -movflags +faststart "${out}_alternado.mp4"
ffmpeg -nostdin -v error -y -f concat -safe 0 -i "$tmp/c" -c copy -movflags +faststart "${out}_dividido.mp4"
