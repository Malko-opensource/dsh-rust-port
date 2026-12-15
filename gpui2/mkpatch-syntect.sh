#!/bin/bash
# Build integrator/gpui-syntect.patch: desktop-gpui/ (shared → farm), a/ = shared, b/ = farm.
set -e
G=$HOME/factory/dsh-rust-port-checks/gpui2; S=$HOME/factory/dsh-rust-port
OUT=$HOME/factory/dsh-rust-port-checks/integrator/gpui-syntect.patch
P=$G/patchstage-syntect; rm -rf $P; mkdir -p $P/a $P/b
rsync -a --exclude target --exclude Cargo.lock.orig --exclude '*.mutorig' $S/desktop-gpui/ $P/a/desktop-gpui/
rsync -a --exclude target --exclude Cargo.lock.orig --exclude '*.mutorig' $G/work/desktop-gpui/ $P/b/desktop-gpui/
cd $P && diff -ruN a b > $OUT || true
cd $S && git apply --check -p1 $OUT && echo APPLY-CHECK-OK
grep -c '^+++ ' $OUT
rm -rf $P
