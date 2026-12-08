#!/usr/bin/env sh
# Prepare the Horizon checkout this mod builds in.
#
#   ./prepare-sdk.sh [checkout]        # default: ../../horizon-sdk, or $HORIZON_SDK
#
# The crate depends on the checkout by path (`horizon-mod-api =
# { path = "../../crates/horizon-mod-api" }`), so it can only build from
# `<checkout>/mods/enchdesc`. This script produces that layout from this
# repository, and nothing else owns it:
#
#   1. the checkout is created at the pinned commit when it is missing,
#   2. `tools/api-host-keep.patch` is applied to its `horizon-mod-api` once,
#   3. this repository is copied to `<checkout>/mods/enchdesc` (its `target/`
#      kept, so an incremental rebuild stays incremental).
#
# Every step is idempotent: running it again on a prepared checkout changes
# nothing. Edit this repository, never the copy under `mods/`.
set -eu

# The Horizon commit the shipped package was built against. Bump it together
# with `Cargo.lock`. It is the checkout's own API that a guest links against, so
# this, not `[package.metadata.horizon] sdk`, is what a rebuild has to match.
HORIZON_COMMIT=2e7d2c6bb6f533224df1c4dfaf67548b9bd2c7c9
HORIZON_URL=https://github.com/Xileon-exe/horizon.git

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
checkout=${1:-${HORIZON_SDK:-$here/../../horizon-sdk}}
mods="$checkout/mods/enchdesc"

say() {
    printf '%s\n' "$*"
}

if [ ! -d "$checkout/crates/horizon-mod-api" ]; then
    say "prepare-sdk: fetching Horizon $HORIZON_COMMIT into $checkout"
    mkdir -p "$checkout"
    git init --quiet "$checkout"
    git -C "$checkout" remote add origin "$HORIZON_URL" 2>/dev/null ||
        git -C "$checkout" remote set-url origin "$HORIZON_URL"
    # `crates/` and `tools/` are what the API generator reads; a full checkout is
    # a game source tree an order of magnitude larger.
    git -C "$checkout" sparse-checkout init --cone
    git -C "$checkout" sparse-checkout set crates tools
    git -C "$checkout" fetch --quiet --depth 1 origin "$HORIZON_COMMIT"
    git -C "$checkout" checkout --quiet FETCH_HEAD
else
    head=$(git -C "$checkout" rev-parse HEAD 2>/dev/null || echo "unknown")
    if [ "$head" != "$HORIZON_COMMIT" ]; then
        say "prepare-sdk: warning: $checkout is at $head, not the pinned $HORIZON_COMMIT"
        say "             the package will record that build; set HORIZON_COMMIT to match"
    fi
fi

patch=$here/tools/api-host-keep.patch
if git -C "$checkout" apply --reverse --check "$patch" 2>/dev/null; then
    say "prepare-sdk: the API patch is already applied"
elif git -C "$checkout" apply --check "$patch" 2>/dev/null; then
    git -C "$checkout" apply "$patch"
    say "prepare-sdk: applied tools/api-host-keep.patch"
else
    say "prepare-sdk: error: tools/api-host-keep.patch does not fit $checkout" >&2
    say "             it was written for $HORIZON_COMMIT; reconcile it by hand" >&2
    exit 1
fi

say "prepare-sdk: copying this repository to $mods"
mkdir -p "$mods"
# The copy is generated: everything but `target/` goes, then the sources come
# back from here. `target/` holds the incremental build and the last package.
# `rust-toolchain.toml` stays out on purpose: `cargo horizon-mod` packs by a fixed
# file list and refuses an unknown root entry, so the pin travels to the build as
# `RUSTUP_TOOLCHAIN`, which `build.sh` reads from the file.
find "$mods" -mindepth 1 -maxdepth 1 ! -name target -exec rm -rf {} +
tar -C "$here" --exclude=./.git --exclude=./target --exclude=./rust-toolchain.toml \
    -cf - . | tar -C "$mods" -xf -

cat <<EOF
prepare-sdk: ready. Build there, not here:

    cd "$mods"
    ./build.sh

EOF
