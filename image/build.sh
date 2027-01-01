#!/bin/sh
# Fenestra image build — rootless. Stages: resolve packages -> build first-party
# binaries -> assemble image (under fakeroot so ownership is recorded as root).
set -eu
cd "$(dirname "$0")/.."
HOSTTOOLS="${HOSTTOOLS:-$HOME/opt/hosttools}"
export PATH="$HOME/.cargo/bin:$HOSTTOOLS/usr/bin:$HOSTTOOLS/usr/sbin:$HOSTTOOLS/sbin:$PATH"
export LD_LIBRARY_PATH="$HOSTTOOLS/usr/lib/x86_64-linux-gnu:$HOSTTOOLS/lib/x86_64-linux-gnu:${LD_LIBRARY_PATH:-}"
FAKELIB="$HOSTTOOLS/usr/lib/x86_64-linux-gnu/libfakeroot/libfakeroot-sysv.so"
FAKED="$HOSTTOOLS/usr/bin/faked-sysv"
VERSION="${1:-$(python3 -c 'import tomllib;print(tomllib.load(open("image/manifest.toml","rb"))["release"]["version"])')}"
python3 -I image/resolve_packages.py --manifest image/manifest.toml --work build/pkg \
  --keyring-deb "${KEYRING_DEB:-$HOME/fenestra-cache/ubuntu-keyring.deb}"
cargo build --release --workspace
fakeroot-sysv -l "$FAKELIB" -f "$FAKED" python3 -I image/build_image.py --skip-extract=false
echo "build complete: build/out/"
