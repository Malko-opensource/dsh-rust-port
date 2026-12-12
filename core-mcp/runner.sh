#!/bin/sh
# Test runner with a 15-minute alarm (macOS has no timeout command).
exec perl -e 'alarm 900; exec @ARGV' "$@"
