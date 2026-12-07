#!/usr/bin/env sh
# Build the mod, prove the wasm's import surface is exactly the host calls it makes, and
# optionally package the label variant.
#
#   ./build.sh                  # normal package, short setting labels
#   ./build.sh --check          # only check the last build
#   ./build.sh --labels         # normal build + ench_desc-0.3.1-labels.hmod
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

"$python" tools/check_imports.py target/horizon-mod/ench_desc.hmod

if [ "$labels" = "long" ] && [ "$mode" != "--check" ]; then
    "$python" tools/make_labels_variant.py \
        target/horizon-mod/ench_desc.hmod \
        target/horizon-mod/ench_desc-0.3.1-labels.hmod
    "$python" tools/check_imports.py target/horizon-mod/ench_desc-0.3.1-labels.hmod
fi
