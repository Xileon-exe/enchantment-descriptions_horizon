#!/usr/bin/env sh
# Build the mod, prove the wasm's import surface is exactly the host calls it makes, and
# optionally package the label variant.
#
#   ./build.sh                  # normal package, short setting labels
#   ./build.sh --check          # only check the last build
#   ./build.sh --labels         # normal build + <id>-<version>-labels.hmod
#
# The label variant is a packaging switch, not a code switch: `ENCHDESC_SETTING_LABELS`
# is `short` by default, and `--labels` (or ENCHDESC_SETTING_LABELS=long) writes a second
# package whose setting label is replaced from `tools/labels-long.json`. The wasm, the
# manifest and every other entry are the normal package's, byte for byte.
#
# The host-call list lives in tools/host-keep.txt: this script reads it into
# HORIZON_MOD_API_HOST_KEEP, so the build and the guard cannot drift apart.
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$here"

python=python
command -v "$python" >/dev/null 2>&1 || python=python3

mode=${1:-build}
case "$mode" in
    build | --check | --labels) ;;
    *)
        echo "usage: ./build.sh [--check|--labels]" >&2
        exit 2
        ;;
esac

# The toolchain the package records. `cargo horizon-mod` packs by a fixed file list, so
# `rust-toolchain.toml` cannot be inside the package; the pin reaches the build as an
# environment variable instead, read from that file when it is here.
if [ -f rust-toolchain.toml ]; then
    toolchain=$(sed -n 's/^channel *= *"\(.*\)"$/\1/p' rust-toolchain.toml | head -1)
    if [ -n "${toolchain:-}" ]; then
        RUSTUP_TOOLCHAIN=$toolchain
        export RUSTUP_TOOLCHAIN
        echo "toolchain: $RUSTUP_TOOLCHAIN"
    fi
fi

# The package's own name and version, so a version bump is one edit.
id=$(sed -n 's/^id *= *"\(.*\)"$/\1/p' horizon-mod.toml | head -1)
version=$(sed -n 's/^version *= *"\(.*\)"$/\1/p' horizon-mod.toml | head -1)
package="target/horizon-mod/$id.hmod"

labels=short
if [ "$mode" = "--labels" ] || [ "${ENCHDESC_SETTING_LABELS:-short}" = "long" ]; then
    labels=long
fi

if [ "$mode" != "--check" ]; then
    keep=$(awk '
        /^[[:space:]]*#/ { next }
        { gsub(/^[[:space:]]+|[[:space:]]+$/, "") }
        NF { printf "%s%s", (seen++ ? "," : ""), $0 }
    ' tools/host-keep.txt)
    echo "host-keep: $keep"
    HORIZON_MOD_API_HOST_KEEP="$keep" HORIZON_MOD_API_OWN_EXPORTS=1 \
        cargo horizon-mod build --wasm
fi

# The guard does not need the toolchain, and must run on the package just written.
unset RUSTUP_TOOLCHAIN
"$python" tools/check_imports.py "$package"

if [ "$labels" = "long" ] && [ "$mode" != "--check" ]; then
    "$python" tools/make_labels_variant.py \
        "$package" \
        "target/horizon-mod/$id-$version-labels.hmod"
    "$python" tools/check_imports.py "target/horizon-mod/$id-$version-labels.hmod"
fi
