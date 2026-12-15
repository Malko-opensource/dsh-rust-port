#!/bin/bash
# capture-port.sh STAGE (before|after): every GPUI parity screen into parity-work/port-STAGE/.
set -e
F=$HOME/factory/dsh-rust-port-checks/gpui2-parity; B=$HOME/dsh-build/gpui2/seed-parity/debug
STAGE=$1; OUT=$F/parity-work/port-$STAGE; H=$F/homes/$STAGE
rm -rf $H $OUT; mkdir -p $H $OUT
$B/gpui2-seed $H/seed > $OUT/seed.log 2>&1
cp -R $H/seed $H/empty; $B/gpui2b-shot empty $H/empty $OUT > $OUT/empty.log 2>&1
cp -R $H/seed $H/main; $B/gpui2b-shot main $H/main $OUT > $OUT/main.log 2>&1
cp -R $H/seed $H/ps; $B/gpui2-shot $H/ps $OUT > $OUT/ps.log 2>&1
mkdir -p $H/welcome; $B/gpui2b-shot welcome $H/welcome $OUT > $OUT/welcome.log 2>&1
cp -R $H/seed $H/updates; $B/gpui2b-shot updates $H/updates $OUT > $OUT/updates.log 2>&1
cp -R $H/seed $H/conv; $B/gpui3-shot $H/conv $OUT > $OUT/conv.log 2>&1
$B/gpui-syntect-shot $H/conv $OUT > $OUT/syntect.log 2>&1
cd $OUT && for f in *.png; do echo "$f $(md5 -q $f)"; done
