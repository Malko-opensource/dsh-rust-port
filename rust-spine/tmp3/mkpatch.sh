# usage: mkpatch.sh <base-dir> <out-patch> ; base-dir mirrors runtime/src and desktop/src
B=$1; OUT=$2
W=~/factory/dsh-rust-port-checks/rust-spine/work
: > $OUT
for top in runtime/src desktop/src; do
  (cd $W && find $top -type f -name '*.rs') | sort | while read f; do
    if ! cmp -s "$B/$f" "$W/$f"; then
      diff -uN --label "a/$f" --label "b/$f" "$B/$f" "$W/$f" >> $OUT
    fi
  done
  (cd $B && find $top -type f -name '*.rs' 2>/dev/null) | sort | while read f; do
    [ -e "$W/$f" ] || diff -uN --label "a/$f" --label "b/$f" "$B/$f" /dev/null >> $OUT
  done
done
grep -c '^+++ ' $OUT
