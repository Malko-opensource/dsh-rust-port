#!/bin/bash
# resource-status.sh — one-screen view of this Mac's build load, for the integrator to check
# between cycles and adjust how many workers run (2026-12-14).
# Shows CPU load, available RAM, swap, free disk, ~/dsh-build size, busy build slots and waiters,
# and the last decisions of the cargo-q.sh resource guard (cargo-queue/monitor.log).
D=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
Q=$D/cargo-queue
ncpu=$(sysctl -n hw.ncpu)
mem=$(( $(sysctl -n hw.memsize) / 1073741824 ))
avail=$(vm_stat | awk -v ps="$(pagesize)" '/Pages free|Pages inactive|Pages speculative|Pages purgeable/{gsub(/\./,"",$NF); n+=$NF} END{printf "%d", n*ps/1073741824}')
echo "cpu:   $ncpu cores, load $(sysctl -n vm.loadavg | tr -d '{}')"
echo "ram:   ${avail}G available of ${mem}G"
echo "swap:  $(sysctl -n vm.swapusage | sed 's/ (encrypted)//')"
echo "disk:  $(df -h "$HOME" | awk 'NR==2{print $4" free of "$2}'), ~/dsh-build $(du -sh "$HOME/dsh-build" 2>/dev/null | cut -f1)"
busy=0
for s in "$Q"/slot-*; do
  [ -d "$s" ] || continue
  p=$(cat "$s/pid" 2>/dev/null)
  if [ -n "$p" ] && kill -0 "$p" 2>/dev/null; then busy=$((busy + 1)); echo "  slot: $(cat "$s/cmd" 2>/dev/null)"; fi
done
waiting=$(ls "$Q/tickets" 2>/dev/null | wc -l | tr -d ' ')
echo "builds: $busy running, $waiting waiting"
[ -f "$Q/monitor.log" ] && { echo "guard (last 5):"; tail -5 "$Q/monitor.log" | sed 's/^/  /'; }
