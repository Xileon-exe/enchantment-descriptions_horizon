#!/usr/bin/env python3
"""Post-build guard: the host calls this mod makes are kept and imported.

The official Horizon SDK is built for the game build the package targets, and its
guest imports every host call the SDK generates. The game carries them all, so the
wasm's `horizon` import list is longer than the calls this mod makes. Two things
are checked:

  1. the calls `src/` makes on its host handles (`host`, `registrar`) are exactly the
     methods named in `tools/host-keep.txt`, the list `build.sh` hands to
     `HORIZON_MOD_API_HOST_KEEP`,
  2. every name in `tools/host-keep.txt` and the `host`/`host_reply` transport, which
     the API always carries, is among the `horizon` names the built wasm imports.

`src/` and `host-keep.txt` are compared by method name rather than by owner: a call
made on the `host` handle imports under the owner of its area, which is `ClientHost`
for most reads but `Backend` for the `keys` area's id reads (`Backend::item_key_id`).
The wasm check below still compares full names, so the owner a kept call really
imports under has to be the one written in `host-keep.txt`. Other `horizon` imports
are the rest of the SDK surface and are accepted.

(1) is checked because the build cannot catch a missing entry in the list: the list
is what `build.sh` hands to the API generator (`HORIZON_MOD_API_HOST_KEEP`), so it
must name every host call `src/` makes. (2) confirms the built wasm kept each listed
call and the transport.

Usage: python tools/check_imports.py [mod.wasm | ench_desc.hmod]
       (default: target/horizon-mod/ench_desc.hmod)
"""

import os
import re
import sys
import zipfile
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
KEEP_FILE = os.path.join(HERE, "host-keep.txt")
SRC_DIR = os.path.join(ROOT, "src")
DEFAULT_ARTIFACT = os.path.join(ROOT, "target", "horizon-mod", "ench_desc.hmod")

# The handles a mod reaches the host through: `host` is the `ClientHost` a hook
# is given, `registrar` the `Registrar` `Hooks::register` is given.
HANDLES = {"host": "ClientHost", "registrar": "Registrar"}
CALL = re.compile(r"\b(host|registrar)\s*\.\s*([A-Za-z_][A-Za-z0-9_]*)\s*\(")

TRANSPORT = ("host", "host_reply")


def error(message):
    print("error: " + message, file=sys.stderr)


def read_keep():
    """The names in host-keep.txt, in file order, and any problem found reading it."""
    names = []
    problems = []
    try:
        with open(KEEP_FILE, encoding="utf-8") as handle:
            for number, raw in enumerate(handle, 1):
                name = raw.strip()
                if not name or name.startswith("#"):
                    continue
                if name in names:
                    problems.append(f"host-keep.txt:{number}: {name} is listed twice")
                    continue
                names.append(name)
    except OSError as problem:
        return [], [f"cannot read {KEEP_FILE}: {problem}"]
    if not names:
        problems.append("host-keep.txt names no host call")
    return names, problems


def strip_comments(text):
    # `//` to the end of the line, which covers `///` and `//!`; src/ has no URLs.
    return "\n".join(line.split("//", 1)[0] for line in text.splitlines())


def source_calls():
    """{method: {files}} for every call src/ makes on a host handle."""
    calls = {}
    for directory, _, files in os.walk(SRC_DIR):
        for file in sorted(files):
            if not file.endswith(".rs"):
                continue
            path = os.path.join(directory, file)
            with open(path, encoding="utf-8") as handle:
                text = strip_comments(handle.read())
            for _handle_name, method in CALL.findall(text):
                calls.setdefault(method, set()).add(
                    os.path.relpath(path, ROOT).replace(os.sep, "/")
                )
    return calls


def method_of(name):
    """The method a kept or imported call names, without its owner."""
    return name.rsplit("::", 1)[-1]


def read_wasm(path):
    if path.endswith(".hmod"):
        with zipfile.ZipFile(path) as package:
            return package.read("mod.wasm")
    with open(path, "rb") as handle:
        return handle.read()


def leb(data, index):
    result = shift = 0
    while True:
        byte = data[index]
        index += 1
        result |= (byte & 0x7F) << shift
        if not byte & 0x80:
            return result, index
        shift += 7


def limits(data, index):
    """Decode a wasm limits record: flags, minimum, and maximum when flagged."""
    flags, index = leb(data, index)
    _, index = leb(data, index)  # minimum
    if flags & 1:
        _, index = leb(data, index)  # maximum
    return index


def wasm_name(data, index):
    size, index = leb(data, index)
    return data[index : index + size].decode("utf-8", "replace"), index + size


def imports(data):
    """(module, field, kind) for every import, reading the import section only."""
    if data[:4] != b"\0asm":
        raise ValueError("not a wasm module")
    found = []
    index = 8
    while index < len(data):
        section = data[index]
        index += 1
        size, index = leb(data, index)
        end = index + size
        if section != 2:
            index = end
            continue
        count, index = leb(data, index)
        for _ in range(count):
            module, index = wasm_name(data, index)
            field, index = wasm_name(data, index)
            kind = data[index]
            index += 1
            if kind == 0:
                _, index = leb(data, index)  # type index
                label = "func"
            elif kind == 1:
                index += 1  # element type
                index = limits(data, index)
                label = "table"
            elif kind == 2:
                index = limits(data, index)
                label = "mem"
            elif kind == 3:
                index += 2  # value type and mutability
                label = "global"
            elif kind == 4:
                index += 1  # tag attribute
                _, index = leb(data, index)  # type index
                label = "tag"
            else:
                raise ValueError(f"unknown import kind {kind}")
            found.append((module, field, label))
        index = end
    return found


def main(argv):
    artifact = argv[1] if len(argv) > 1 else DEFAULT_ARTIFACT

    keep, problems = read_keep()
    calls = source_calls()

    kept_methods = {method_of(name): name for name in keep}
    for method in sorted(set(calls) - set(kept_methods)):
        where = ", ".join(sorted(calls[method]))
        problems.append(
            f"src calls {method} ({where}) but host-keep.txt does not name it:\n"
            "         the build answers an unlisted call with `unreachable!()`, the\n"
            "         wasm loses the import, and the mod traps at load"
        )
    for method in sorted(set(kept_methods) - set(calls)):
        problems.append(
            f"host-keep.txt names {kept_methods[method]} but no file in src/ calls it:\n"
            "         a listed call the mod never makes would be kept in the wasm unused"
        )

    wasm = None
    try:
        wasm = read_wasm(artifact)
    except (OSError, KeyError, zipfile.BadZipFile) as problem:
        problems.append(f"cannot read the wasm in {artifact}: {problem}")

    if wasm is not None:
        try:
            found = imports(wasm)
        except (IndexError, ValueError) as problem:
            problems.append(f"{artifact}: cannot read its import section: {problem}")
            found = None
        if found is not None:
            actual = {field.split("#", 1)[0] for module, field, _ in found if module == "horizon"}
            expected = set(keep) | set(TRANSPORT)
            for name in sorted(expected - actual):
                problems.append(
                    f"the wasm does not import {name}, which host-keep.txt lists:\n"
                    "         a listed name the mod no longer calls, or a lost import"
                )
            modules = Counter(module for module, _, _ in found)
            print(f"wasm: {artifact}")
            print(f"  imports: {len(found)} total - " + ", ".join(
                f"{module} {count}" for module, count in sorted(modules.items())
            ))
            print(f"  horizon: {len(actual)} names, including the "
                  f"{len(keep)} host calls of host-keep.txt + "
                  f"{len(TRANSPORT)} transport names")

    if problems:
        for problem in problems:
            error(problem)
        return 1

    print(f"host-keep.txt: {len(keep)} host calls, all of them called by src/")
    print(
        f"ok: the wasm imports those {len(keep)} calls and the "
        f"{len(TRANSPORT)} transport names"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
