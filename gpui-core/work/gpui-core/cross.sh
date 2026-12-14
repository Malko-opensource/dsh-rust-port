# cross.sh: cargo check --target for desktop-core, runtime and gpui-spike (1.100.1, --keep-going),
# summarizing which crates check and which build scripts / crates fail.
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
C=~/factory/dsh-rust-port-checks
T=$C/gpui-core/work/gpui-core/cross; mkdir -p $T
for target in x86_64-pc-windows-msvc x86_64-unknown-linux-gnu; do
  for crate in runtime desktop-core gpui-spike; do
    case $crate in gpui-spike) dir=$C/gpui-spike;; *) dir=$C/gpui-core/$crate;; esac
    log=$T/$crate-$target.log
    (cd $dir && $Q check --offline --keep-going --target $target --lib --tests --message-format short > $log 2>&1); rc=$?
    echo "== $crate $target EXIT $rc: $(grep -c '^ *Checking\|^ *Compiling' $log) units built"
    grep -E "^error: failed to run custom build command|^error: could not compile|^error\[|^error: linking" $log | sed -E 's/ \(.*\)`/`/' | sort | uniq -c | head -12
  done
done
