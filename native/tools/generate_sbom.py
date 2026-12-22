#!/usr/bin/env python3
"""Generate a pinned CycloneDX SBOM and human-readable third-party manifest.

Uses only `cargo metadata --locked --offline --filter-platform`; no network.
The committed manifest covers the Linux target built and qualified by CI.
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def cargo_metadata():
    command = ["cargo", "metadata", "--locked", "--offline", "--format-version", "1",
               "--filter-platform", "x86_64-unknown-linux-gnu", "--manifest-path", str(ROOT / "Cargo.toml")]
    return json.loads(subprocess.check_output(command, text=True))


def spdx(expression):
    # Cargo manifests occasionally use slash for alternatives; both mean OR here.
    return expression.replace("/", " OR ") if expression else "NOASSERTION"


def build(metadata):
    packages = {p["id"]: p for p in metadata["packages"]}
    resolve = metadata["resolve"]
    root_id = resolve["root"]
    root = packages[root_id]
    edges = {n["id"]: n.get("deps", []) for n in resolve["nodes"]}
    reachable = set()
    pending = [root_id]
    while pending:
        current = pending.pop()
        if current in reachable:
            continue
        reachable.add(current)
        for dep in edges.get(current, []):
            pending.append(dep["pkg"])
    direct = {d["pkg"] for d in edges.get(root_id, [])}
    ref = lambda p: f"pkg:cargo/{p['name']}@{p['version']}"  # noqa: E731
    components = []
    for package in sorted((packages[i] for i in reachable if i != root_id), key=lambda p: (p["name"], p["version"])):
        item = {
            "type": "library", "bom-ref": ref(package), "name": package["name"],
            "version": package["version"], "scope": "required",
            "licenses": [{"expression": spdx(package.get("license"))}],
            "purl": ref(package),
            "properties": [
                {"name": "ozma-native:direct", "value": "true" if package["id"] in direct else "false"},
            ],
        }
        if package.get("repository"):
            item["externalReferences"] = [{"type": "vcs", "url": package["repository"]}]
        if package.get("checksum"):
            item["hashes"] = [{"alg": "SHA-256", "content": package["checksum"]}]
        components.append(item)
    dependencies = [{"ref": ref(packages[i]), "dependsOn": sorted(ref(packages[d["pkg"]]) for d in edges.get(i, []))}
                    for i in sorted(reachable)]
    sbom = {
        "bomFormat": "CycloneDX", "specVersion": "1.5", "version": 1,
        "metadata": {
            "tools": {"components": [{"type": "application", "name": "generate_sbom.py", "version": "1"}]},
            "component": {"type": "application", "bom-ref": ref(root), "name": root["name"],
                          "version": root["version"], "licenses": [{"expression": spdx(root["license"])}],
                          "purl": ref(root)},
            "properties": [
                {"name": "target", "value": "x86_64-unknown-linux-gnu"},
                {"name": "source", "value": "Cargo.lock via cargo metadata --locked --offline"},
            ],
        },
        "components": components, "dependencies": dependencies,
    }
    return sbom, packages, reachable, direct, edges


def manifest(sbom, packages, reachable, direct):
    lines = ["# Third-party component manifest — Ozma Native", "",
             "Generated from `Cargo.lock` with `tools/generate_sbom.py` for `x86_64-unknown-linux-gnu`.",
             f"The SBOM contains **{len(sbom['components'])} third-party packages** and the first-party `ozma-native` component (MIT).",
             "The table below lists every resolved package, direct or transitive, with the SPDX expression declared by its crate.",
             "Crate source archives include their license texts; retain those notices when redistributing a binary. The SBOM records",
             "the exact versions, registries and checksums resolved by the locked build. This manifest is an inventory, not legal advice.", "",
             "## Cargo components", "", "| Component | Version | Relationship | SPDX license | Source |", "|---|---:|---|---|---|"]
    rows = []
    for package in sbom["components"]:
        rows.append(f"| `{package['name']}` | {package['version']} | {'direct' if package['properties'][0]['value'] == 'true' else 'transitive'} | {package['licenses'][0]['expression']} | {package.get('externalReferences', [{'url': 'https://crates.io/crates/' + package['name']}])[0]['url']} |")
    lines.extend(rows)
    lines.extend(["", "## Native/platform requirements (not vendored Cargo components)", "",
                  "The binary links at runtime or build time against platform facilities: Linux glibc and dynamic loader; Vulkan loader and graphics driver; X11/XCB and/or Wayland client libraries; `libxkbcommon` / `libxkbcommon-x11`; ALSA (`libasound`).",
                  "Their copyright notices and licenses are supplied by the operating system or driver packages and are not copied into this repository. CI on Ubuntu installs `libasound2-dev`, `libxkbcommon-x11-0`, `pkg-config`, `mesa-vulkan-drivers`, `libvulkan1` and `xvfb`.",
                  "Software Mesa lavapipe may be used in CI; local evidence used the installed NVIDIA driver. Recheck redistribution obligations for a packaged binary and any bundled driver or library.", ""])
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="verify committed files match metadata")
    args = parser.parse_args()
    metadata = cargo_metadata()
    sbom, packages, reachable, direct, _ = build(metadata)
    sbom_text = json.dumps(sbom, indent=2, sort_keys=False) + "\n"
    manifest_text = manifest(sbom, packages, reachable, direct)
    targets = [(ROOT / "SBOM.cdx.json", sbom_text), (ROOT / "THIRD_PARTY_LICENSES.md", manifest_text)]
    if args.check:
        mismatches = [str(path.relative_to(ROOT)) for path, expected in targets if not path.exists() or path.read_text() != expected]
        if mismatches:
            raise SystemExit("out of date: " + ", ".join(mismatches))
        print(f"SBOM and manifest match {len(sbom['components'])} resolved packages")
    else:
        for path, text in targets:
            path.write_text(text, encoding="utf-8")
        print(f"Wrote {len(sbom['components'])} third-party components")


if __name__ == "__main__":
    main()
