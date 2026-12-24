#!/usr/bin/env bash
# Fills the Homebrew and AUR templates with a release's version and checksums:
#   packaging/packages.sh 0.2.0 SHA256SUMS out/
# release.yml keeps the result as the artifact "packages"; publishing is in docs/development.md.
set -euo pipefail

version=$1 sums=$2 out=$3
here=$(cd "$(dirname "$0")" && pwd)

sha() {
  local hash
  hash=$(awk -v file="$1" '$2 == file || $2 == "*" file { print $1 }' "$sums")
  [[ $hash =~ ^[0-9a-f]{64}$ ]] || { echo "No checksum for $1 in $sums" >&2; exit 1; }
  echo "$hash"
}

# Assigned one by one: a failing sha() then stops the script (set -e).
cli_macos=$(sha "keybund-cli-$version-universal-macos.tar.gz")
cli_x86_64=$(sha "keybund-cli-$version-x86_64-linux.tar.gz")
cli_aarch64=$(sha "keybund-cli-$version-aarch64-linux.tar.gz")
dmg=$(sha "Keybund_${version}_universal.dmg")
deb_amd64=$(sha "Keybund_${version}_amd64.deb")
deb_arm64=$(sha "Keybund_${version}_arm64.deb")

fill() {
  mkdir -p "$(dirname "$2")"
  sed -e "s/@VERSION@/$version/g" \
    -e "s/@SHA_CLI_MACOS@/$cli_macos/" \
    -e "s/@SHA_CLI_X86_64@/$cli_x86_64/" \
    -e "s/@SHA_CLI_AARCH64@/$cli_aarch64/" \
    -e "s/@SHA_DMG@/$dmg/" \
    -e "s/@SHA_DEB_AMD64@/$deb_amd64/" \
    -e "s/@SHA_DEB_ARM64@/$deb_arm64/" \
    "$1" > "$2"
}

fill "$here/homebrew/keybund.rb.in" "$out/homebrew/Formula/keybund.rb"
fill "$here/homebrew/keybund-app.rb.in" "$out/homebrew/Casks/keybund-app.rb"
fill "$here/aur/PKGBUILD.in" "$out/aur/PKGBUILD"
fill "$here/aur/SRCINFO.in" "$out/aur/.SRCINFO"
