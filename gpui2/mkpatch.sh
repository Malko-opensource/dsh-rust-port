#!/bin/bash
# Build integrator/gpui2.patch: desktop-gpui/ (new) + .github/workflows/port-ci.yml, a/ = shared, b/ = farm.
set -e
G=$HOME/factory/dsh-rust-port-checks/gpui2; S=$HOME/factory/dsh-rust-port
P=$G/patchstage; rm -rf $P; mkdir -p $P/a/.github/workflows $P/b/.github/workflows $P/b/desktop-gpui
cp $S/.github/workflows/port-ci.yml $P/a/.github/workflows/
cp $G/work/.github/workflows/port-ci.yml $P/b/.github/workflows/
rsync -a --exclude target --exclude '*.mutorig' $G/work/desktop-gpui/ $P/b/desktop-gpui/
cd $P && diff -ruN a b > $HOME/factory/dsh-rust-port-checks/integrator/gpui2.patch || true
cd $S && git apply --check -p1 $HOME/factory/dsh-rust-port-checks/integrator/gpui2.patch && echo APPLY-CHECK-OK
grep -c '^+++ ' $HOME/factory/dsh-rust-port-checks/integrator/gpui2.patch
