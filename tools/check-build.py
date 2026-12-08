#!/usr/bin/env python3
"""Check the built package against the game build it has to load on.

`docs/PARITY.md` used to record this by hand, from a search of `horizon-client.exe`.
This is that search, so it can be repeated for every nightly.

What is checked in the game binary, by exact ASCII bytes:

  * every `horizon` import the package's wasm carries, by its name (the part of the
    import field before `#`), and
  * every hook the mod answers, by the hook's own name.

The layout hash after `#` is not searched for: the loader matches a call by the
name alone, stripping whatever follows `#` (`crates/horizon-mod-wasm/src/calls.rs`,
`import.split_once('#')`), and the game computes the hash rather than storing it as
text. The hashes are printed for the record, and the wasm is checked to carry one
per call.

The `env` and `GOT.*` imports are not checked either: they come from the shared
`horizon-wasm-std`, not from the game binary.

Usage:
    python tools/check-build.py [package.hmod] [--exe PATH]

Defaults: `target/horizon-mod/ench_desc.hmod`, and the game at
`$HORIZON_CLIENT_EXE` or the usual install paths. Exit 1 on any missing name, an
unreadable package, or no game binary to read.
"""

import glob
import os
import sys

from check_imports import imports, read_wasm

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT_PACKAGE = os.path.join(ROOT, "target", "horizon-mod", "ench_desc.hmod")

# The hooks `src/lib.rs` answers, in the order the file declares them. They are the
# exports the loader asks a guest about; each one must also occur in that file, so
# this list cannot drift from the code.
HOOKS = [
    "register",
    "register_configs",
    "config_loading",
    "config_reloading",
    "screen_opening",
    "screen_init_post",
    "item_tooltip",
]

TRANSPORT = {"host", "host_reply"}


def game_candidates():
    """Where the game binary usually sits, after $HORIZON_CLIENT_EXE."""
    found = []
    home = os.path.expanduser("~")
    appdata = os.environ.get("APPDATA")
    local = os.environ.get("LOCALAPPDATA")
    patterns = [
        os.path.join(home, ".local", "share", "horizon", "**", "horizon-client"),
        os.path.join(home, "Library", "Application Support", "horizon", "**", "horizon-client"),
    ]
    if appdata:
        patterns.append(os.path.join(appdata, "horizon", "**", "horizon-client.exe"))
    if local:
        patterns.append(os.path.join(local, "horizon", "**", "horizon-client.exe"))
    for pattern in patterns:
        found.extend(sorted(glob.glob(pattern, recursive=True)))
    return found


def main(argv):
    package = DEFAULT_PACKAGE
    exe = os.environ.get("HORIZON_CLIENT_EXE")
    rest = list(argv[1:])
    while rest:
        argument = rest.pop(0)
        if argument == "--exe":
            if not rest:
                print("error: --exe needs a path", file=sys.stderr)
                return 2
            exe = rest.pop(0)
        elif argument.startswith("--"):
            print(f"error: unknown option {argument}", file=sys.stderr)
            return 2
        else:
            package = argument

    if not exe:
        candidates = game_candidates()
        if not candidates:
            print(
                "error: no horizon-client.exe found. Pass --exe, or set HORIZON_CLIENT_EXE,\n"
                "       to the game binary of the build this package was made for.",
                file=sys.stderr,
            )
            return 2
        exe = candidates[0]

    try:
        wasm = read_wasm(package)
    except (OSError, KeyError, Exception) as problem:  # noqa: BLE001 - report, don't trace
        print(f"error: cannot read the wasm in {package}: {problem}", file=sys.stderr)
        return 1
    try:
        found = imports(wasm)
    except (IndexError, ValueError) as problem:
        print(f"error: {package}: cannot read its import section: {problem}", file=sys.stderr)
        return 1

    calls = [field for module, field, _ in found if module == "horizon"]
    names = []
    for field in calls:
        name = field.split("#", 1)[0]
        # The two transport imports are plain names; every host call carries its layout
        # hash after `#`, which this package must have one of per call.
        if name not in TRANSPORT and "#" not in field:
            print(f"error: {name} carries no layout hash", file=sys.stderr)
            return 1
        names.append(name)

    source = os.path.join(ROOT, "src", "lib.rs")
    with open(source, encoding="utf-8") as handle:
        code = handle.read()
    for hook in HOOKS:
        if f"fn {hook}(" not in code:
            print(
                f"error: {hook} is listed here but src/lib.rs declares no such hook",
                file=sys.stderr,
            )
            return 1

    try:
        with open(exe, "rb") as handle:
            binary = handle.read()
    except OSError as problem:
        print(f"error: cannot read {exe}: {problem}", file=sys.stderr)
        return 1

    wanted = [name for name in names if name not in TRANSPORT]
    print(f"package: {package}")
    print(f"game:    {exe} ({len(binary)} bytes)")

    problems = []
    print("host calls this package imports:")
    for field, name in zip(calls, names):
        if name in TRANSPORT:
            continue
        present = name.encode() in binary
        print(f"  {'ok  ' if present else 'MISS'} {field}")
        if not present:
            problems.append(name)
    print("hooks this package answers:")
    for hook in HOOKS:
        present = hook.encode() in binary
        print(f"  {'ok  ' if present else 'MISS'} {hook}")
        if not present:
            problems.append(hook)

    if problems:
        print()
        for name in problems:
            print(f"error: {name} does not occur in {exe}", file=sys.stderr)
        return 1

    print()
    print(
        f"ok: {len(wanted)} host calls and {len(HOOKS)} hooks all occur in this game build"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
