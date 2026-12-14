#!/bin/bash
# Frees SSD space (integrator, 2026-12-12):
#  1. idle build dirs (nothing written for 15 min): drop all rustc incremental caches;
#     Also drop leftover codegen object files (deps/*.o): the linked binaries don't need them and
#     rustc never removes stale ones, so they piled up to tens of thousands per crate;
#  2. every build dir: drop incremental caches of crate/target variants untouched for 2 hours
#     (old feature or cfg combinations, e.g. from mutation runs). An active compile writes its
#     own session dir, so a 2-hour-old one is not in use.
# Incremental caches are only a speed-up; the next build of that variant recompiles it.
B=$HOME/dsh-build
for d in "$B"/*/; do
  d=${d%/}
  [ -d "$d" ] || continue
  if [ -z "$(find "$d" -maxdepth 4 -newermt '-15 minutes' -print -quit 2>/dev/null)" ]; then
    find "$d" -type d -name incremental -prune -print 2>/dev/null | while read -r inc; do
      find "$inc" -mindepth 1 -delete 2>/dev/null
    done
    find "$d" -path '*/deps/*.o' -type f -delete 2>/dev/null
    find "$d" -path '*/build/*/out/*.rcgu.o' -type f -delete 2>/dev/null  # cargo 1.100 build-dir layout
  else
    find "$d" -type d -name incremental -prune -print 2>/dev/null | while read -r inc; do
      for v in "$inc"/*/; do
        v=${v%/}
        [ -d "$v" ] || continue
        if [ -z "$(find "$v" -newermt '-120 minutes' -print -quit 2>/dev/null)" ]; then
          find "$v" -delete 2>/dev/null
        fi
      done
    done
  fi
done
df -h / | tail -1
