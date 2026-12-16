"""Sammelt die Lizenztexte der eingebundenen Rust-Bibliotheken fuer das Paket."""
import json, pathlib, subprocess
meta = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", "x86_64-unknown-linux-gnu"]))
for p in sorted(meta["packages"], key=lambda p: p["name"]):
    if p["source"] is None:
        continue
    print(f"=== {p['name']} {p['version']} ({p['license']}) {p['repository'] or ''}\n")
    for f in sorted(pathlib.Path(p["manifest_path"]).parent.iterdir()):
        if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "UNLICENSE", "NOTICE")):
            print(f.read_text(errors="replace").strip(), "\n")
