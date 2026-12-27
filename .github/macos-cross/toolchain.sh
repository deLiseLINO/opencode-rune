#!/usr/bin/env bash
# Prepares what x86_64 Linux needs to run apps/desktop/scripts/build-app.sh for aarch64-apple-darwin, without
# an Apple SDK: C headers and the libSystem stub from Zig, stubs for the other libraries from symbols.txt, and
# stand-ins for the macOS commands the script calls. Needs clang, LLVM's tools, node, python3 and zip.
#
#   .github/macos-cross/toolchain.sh DIR && source DIR/env
set -euo pipefail
dir=${1:?usage: toolchain.sh DIR}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
mkdir -p "$dir"
dir=$(cd "$dir" && pwd)

fetch() { # URL SHA256 FOLDER: unpacks an archive into FOLDER, once
  [ ! -d "$dir/$3" ] || return 0
  local archive=$dir/$3.download
  curl -fsSL --retry 5 --retry-all-errors -o "$archive" "$1"
  echo "$2  $archive" | sha256sum --check --quiet
  rm -rf "$dir/$3.part"
  mkdir "$dir/$3.part"
  tar -xf "$archive" -C "$dir/$3.part" --strip-components=1
  mv "$dir/$3.part" "$dir/$3"
  rm "$archive"
}

# The Zig that crates/terminal pins, so that one download serves both.
read -r zig_url zig_sha < <(sed -nE '/url: ".*x86_64-linux/{s/.*"(.*)".*/\1/;h;n;s/.*sha256: "(.*)".*/\1/;H;x;s/\n/ /;p;}' "$root/crates/terminal/build_support.rs")
fetch "$zig_url" "$zig_sha" "$(basename "$zig_url" .tar.xz)"
zig=$dir/$(basename "$zig_url" .tar.xz)
fetch 'https://github.com/indygreg/apple-platform-rs/releases/download/apple-codesign%2F0.29.0/apple-codesign-0.29.0-x86_64-unknown-linux-musl.tar.gz' \
  dbe85cedd8ee4217b64e9a0e4c2aef92ab8bcaaa41f20bde99781ff02e600002 apple-codesign-0.29.0

# The version the linker records as the SDK's. AppKit chooses the app's look by it, so it is what macOS builds had.
sysroot=$dir/sysroot
rm -rf "$sysroot"
mkdir -p "$sysroot/usr/lib"
echo '{"CanonicalName":"macosx26.5","Version":"26.5","MaximumDeploymentTarget":"26.5.99"}' > "$sysroot/SDKSettings.json"
ln -s "$zig/lib/libc/include/any-darwin-any" "$sysroot/usr/include"
# The stub lists most names for arm64e only, and for a variant lld does not know; the app links for arm64.
sed -E 's/arm64e(\.x1)?-/arm64-/g' "$zig/lib/libc/darwin/libSystem.tbd" > "$sysroot/usr/lib/libSystem.tbd"
for name in c m pthread dl; do ln -s libSystem.tbd "$sysroot/usr/lib/lib$name.tbd"; done
awk -v root="$sysroot" '
  function finish() { if (file != "") { print (names == "" ? "exports: []" : "exports:\n  - targets: [ arm64-macos ]\n    symbols: [ " names " ]") "\n..." > file; close(file) } }
  /^\// {
    finish()
    names = ""
    file = $1
    sub(/\/Versions\/[^\/]*\//, "/", file)
    sub(/(\.[A-Z0-9])?\.dylib$/, "", file)
    file = root file ".tbd"
    folder = file
    sub(/\/[^\/]*$/, "", folder)
    system("mkdir -p \"" folder "\"")
    print "--- !tapi-tbd\ntbd-version: 4\ntargets: [ arm64-macos ]\ninstall-name: \"" $1 "\"\ncompatibility-version: " $2 "\ncurrent-version: " $3 > file
    next
  }
  /^_/ { names = names (names == "" ? "" : ", ") $1 }
  END { finish() }
' "$here/symbols.txt"

llvm=${LLVM_BIN:-/usr/lib/llvm-$(clang -dumpversion | cut -d. -f1)/bin}
rm -rf "$dir/bin"
cp -R "$here/bin" "$dir/bin"
for tool in nm strip dwarfdump ar ranlib; do ln -s "$llvm/llvm-$tool" "$dir/bin/$tool"; done
ln -s "$llvm/dsymutil" "$dir/bin/dsymutil"
ln -s "$(cd "$root" && rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld/ld64.lld" "$dir/bin/ld64.lld"
ln -s "$dir/apple-codesign-0.29.0/rcodesign" "$dir/bin/rcodesign"

cat > "$dir/env" <<ENV
export MACOS_CROSS="$dir"
export MACOS_CROSS_LLVM="$llvm"
export PATH="$dir/bin:\$PATH"
export SDKROOT="$sysroot"
export ZIG="$dir/bin/zig"
export MACOS_CROSS_ZIG="$zig/zig"
export CC_aarch64_apple_darwin="$dir/bin/macos-clang"
export AR_aarch64_apple_darwin="$dir/bin/ar"
export OPENCODE_RUNE_TARGET=aarch64-apple-darwin
ENV
