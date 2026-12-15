#!/bin/bash
# Make a macOS app bundle around a built dsh-desktop-gpui binary:
#   bundle.sh BINARY OUT_DIR [SCHEME]
# The bundle declares the `dsh:` URL scheme (Info.plist). LaunchServices
# registers a bundle's schemes once the bundle is launched or opened, so a
# test or development bundle should pass its own SCHEME (for example
# `dsh-dev-test`) and unregister it afterwards:
#   /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -u OUT_DIR/DSH.app
set -euo pipefail
binary=$1; out=$2; scheme=${3:-dsh}
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
app="$out/DSH.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$binary" "$app/Contents/MacOS/dsh-desktop-gpui"
sed "s#<string>dsh</string>#<string>$scheme</string>#" "$here/Info.plist" > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist" >/dev/null
echo "$app"
