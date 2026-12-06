"""Build the label-variant package: the normal .hmod with only the two setting
labels (and nothing else) replaced, one entry per locale from
`tools/labels-long.json`.

    python tools/make_labels_variant.py target/horizon-mod/ench_desc.hmod \
        target/horizon-mod/ench_desc-0.3.0-labels.hmod

The wasm, the manifest, every other language string and every other entry are
copied byte for byte; the check below refuses a variant whose locale lost or
gained a key.
"""

import json
import sys
import zipfile

KEYS = ("enchdesc.setting.enabled", "enchdesc.setting.display_activate_text")
LANGS = "assets/ench_desc/lang/"


def main(source, destination, labels_file="tools/labels-long.json"):
    with open(labels_file, encoding="utf-8") as handle:
        labels = json.load(handle)
    assert len(labels) == 25, len(labels)

    with zipfile.ZipFile(source) as original:
        entries = [(info, original.read(info)) for info in original.infolist()]

    seen = set()
    out = []
    for info, data in entries:
        if info.filename.startswith(LANGS) and info.filename.endswith(".json"):
            locale = info.filename[len(LANGS) : -len(".json")]
            assert locale in labels, locale
            text = data.decode("utf-8")
            before = json.loads(text)
            for key in KEYS:
                old = before[key]
                new = labels[locale][
                    "display_activate_text" if key.endswith("display_activate_text") else "enabled"
                ]
                old_fragment = '"%s":%s' % (key, json.dumps(old, ensure_ascii=False))
                new_fragment = '"%s":%s' % (key, json.dumps(new, ensure_ascii=False))
                assert text.count(old_fragment) == 1, (locale, key)
                text = text.replace(old_fragment, new_fragment)
            after = json.loads(text)
            # Only the two label values changed: same keys, same order, same text elsewhere.
            assert list(after) == list(before), locale
            changed = [key for key in before if before[key] != after[key]]
            assert sorted(changed) == sorted(KEYS), (locale, changed)
            out.append((info, text.encode("utf-8")))
            seen.add(locale)
        else:
            out.append((info, data))
    assert len(seen) == 25, sorted(set(labels) - seen)

    with zipfile.ZipFile(destination, "w") as variant:
        for info, data in out:
            variant.writestr(info, data)
    print("wrote", destination, "with", len(out), "entries")


if __name__ == "__main__":
    main(*sys.argv[1:3])
