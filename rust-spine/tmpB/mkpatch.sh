# usage: mkpatch.sh <base-dir> <new-dir> <out-patch>
B=$1; N=$2; OUT=$3
: > $OUT
for top in runtime/src desktop/src; do
  ( (cd $N && find $top -type f -name '*.rs'); (cd $B && find $top -type f -name '*.rs') ) | sort -u | while read f; do
    if ! cmp -s "$B/$f" "$N/$f"; then
      if [ -e "$B/$f" ] && [ -e "$N/$f" ]; then diff -u --label "a/$f" --label "b/$f" "$B/$f" "$N/$f" >> $OUT
      elif [ -e "$N/$f" ]; then diff -uN --label /dev/null --label "b/$f" /dev/null "$N/$f" >> $OUT
      else diff -uN --label "a/$f" --label /dev/null "$B/$f" /dev/null >> $OUT; fi
    fi
  done
done
grep -c '^+++ ' $OUT
