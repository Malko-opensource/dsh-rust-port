N=$1
cd ~/factory/dsh-rust-port-checks/rust-spine/work
node tools/original-replay.mjs run --port ~/dsh-build/rust-spine-bins/dsh-$N --name spine-$N snapshots/sdk > ../tmpB/replay-$N.log 2>&1
tail -12 ../tmpB/replay-$N.log | grep -E 'passed|failed|total'
node -e '
const a=require(process.argv[1]),b=require(process.argv[2]);
const m=r=>{const o={};for(const t of (r.scenarios))o[t.name]=t.status;return o};
const x=m(a),y=m(b);let d=0;for(const k of new Set([...Object.keys(x),...Object.keys(y)]))if(x[k]!==y[k]){d++;console.log("DIFF",k,x[k],y[k])}
console.log("keys",Object.keys(y).length,"diffs",d)' $PWD/inventory/replay/spine-A5d.json $PWD/inventory/replay/spine-$N.json
