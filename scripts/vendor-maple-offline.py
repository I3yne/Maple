#!/usr/bin/env python3
"""Maple-side offline vendor driver (restricted-egress sandboxes only).

Why this exists (O-19: copy into Maple's tree and change the copy):
Mint's docs/MINT/scripts/bootstrap-offline.py vendors from *Mint's*
Cargo.lock and deliberately prunes the optional edges that *Maple's*
committed Cargo.lock records (smol_str -> borsh -> bytes + cfg_aliases,
plus the registry-only weak feature lines `std = ["borsh?/std"]` /
`std = ["bytes?/std"]`). With that vendor tree, `cargo build --locked`
fails in the sandbox because cargo's offline resolve disagrees with the
committed lock. This driver reuses Mint's fetch/vendoring helpers
(read-only import), vendors the three missing packages from Maple's own
Cargo.lock, and restores the registry-shaped edges so that
`cargo generate-lockfile --offline` reproduces the committed Cargo.lock
byte-for-byte (the driver asserts that and restores the lock on any
mismatch).

Network: GitHub (api.github.com + codeload.github.com) only. It writes
into docs/MINT/.cargo/vendor — generated, git-ignored space — never
into any tracked file (O-19).

    source docs/MINT/tools/env.sh && python3 scripts/vendor-maple-offline.py
"""
from __future__ import annotations

import hashlib
import importlib.util
import os
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
MINT_BOOT = ROOT / "docs/MINT/scripts/bootstrap-offline.py"
VENDOR = ROOT / "docs/MINT/.cargo/vendor"
LOCK = ROOT / "Cargo.lock"

if not VENDOR.is_dir():
    raise SystemExit(
        "docs/MINT/.cargo/vendor missing — run "
        "MINT_SANDBOX_OFFLINE=1 bash docs/MINT/scripts/setup-tools.sh first."
    )

os.environ.setdefault("MINT_SANDBOX_OFFLINE", "1")
spec = importlib.util.spec_from_file_location("mint_boot", MINT_BOOT)
boot = importlib.util.module_from_spec(spec)
spec.loader.exec_module(boot)

import tomllib  # noqa: E402  (python >= 3.11; setup-tools requires it too)

# Registry-shaped edges Maple's committed lock contains, which Mint's
# normalizer prunes because Mint's own graph never enables them. The
# lockfile records package edges only, never optionality or features,
# so making `bytes` required on borsh is lock-equivalent to the
# registry's optional+weak shape while being deterministic offline.
PATCH_DEPS = {
    "smol_str": {"borsh": {"version": "1.4.0", "optional": True, "default-features": False}},
    "borsh": {"bytes": {"version": "1"}},  # required: edge must exist in the resolve
}
PATCH_FEATURES = {
    "smol_str": {"std": ["borsh?/std"]},
}
# `bytes` is required on borsh, so a `bytes?/std` weak line would be a
# cargo manifest error ("`?` on a non-optional dependency"); drop it if
# an earlier patch (or Mint's normalizer leftovers) left one behind.
DROP_FEATURES = {
    "borsh": {"std": ["bytes?/std"]},
}


def apply_patches(target: pathlib.Path, name: str) -> None:
    manifest = target / "Cargo.toml"
    if not manifest.is_file():
        return
    doc = tomllib.loads(manifest.read_text())
    changed = False
    deps = doc.setdefault("dependencies", {})
    for dep_name, dep_spec in PATCH_DEPS.get(name, {}).items():
        if dep_name not in deps:
            deps[dep_name] = dep_spec
            changed = True
    feats = doc.setdefault("features", {})
    for feat_name, values in PATCH_FEATURES.get(name, {}).items():
        slot = feats.setdefault(feat_name, [])
        for value in values:
            if value not in slot:
                slot.append(value)
                changed = True
    for feat_name, values in DROP_FEATURES.get(name, {}).items():
        slot = feats.get(feat_name)
        if slot:
            kept = [v for v in slot if v not in values]
            if kept != slot:
                feats[feat_name] = kept
                changed = True
    if changed:
        try:
            import tomli_w
        except ImportError:
            subprocess.run(
                [sys.executable, "-m", "pip", "install", "--target", "/tmp/mint-bootstrap/python", "tomli-w"],
                check=True,
            )
            sys.path.insert(0, "/tmp/mint-bootstrap/python")
            import tomli_w
        manifest.write_bytes(tomli_w.dumps(doc).encode())


_orig_normalize = boot.normalize_manifest


def normalize_manifest(target, workspace_root, name):
    _orig_normalize(target, workspace_root, name)
    apply_patches(target, name)


boot.normalize_manifest = normalize_manifest

NEEDED = [("borsh", "1.9.0"), ("bytes", "1.12.2"), ("cfg_aliases", "0.2.2")]


def main() -> int:
    # A tree produced by Mint's bootstrap alone always lacks the registry
    # weak line on smol_str; patch it in place (no re-vendor needed).
    smol = VENDOR / "smol_str-0.3.4"
    if smol.is_dir() and "borsh?/std" not in (smol / "Cargo.toml").read_text():
        apply_patches(smol, "smol_str")
        print("patched vendored smol_str-0.3.4 with registry borsh edge", flush=True)

    for name, version in NEEDED:
        target = VENDOR / f"{name}-{version}"
        if (target / ".cargo-checksum.json").exists():
            apply_patches(target, name)
            print(f"already vendored: {name} {version} (patches verified)", flush=True)
            continue
        boot.vendor_one((name, version))
        apply_patches(target, name)

    # The acceptance test: offline resolve must equal the committed lock.
    committed = LOCK.read_bytes()
    result = subprocess.run(
        ["cargo", "generate-lockfile", "--offline"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        LOCK.write_bytes(committed)
        sys.stderr.write(result.stdout + result.stderr)
        print("vendor-maple-offline: FAIL — cargo generate-lockfile --offline errored (lock restored)", flush=True)
        return 1
    regenerated = LOCK.read_bytes()
    if regenerated != committed:
        pathlib.Path("/tmp/lock-committed.tmp").write_bytes(committed)
        pathlib.Path("/tmp/lock-regen.tmp").write_bytes(regenerated)
        show = subprocess.run(
            ["diff", "-u", "/tmp/lock-committed.tmp", "/tmp/lock-regen.tmp"],
            capture_output=True,
            text=True,
        )
        LOCK.write_bytes(committed)
        sys.stderr.write(show.stdout)
        print("vendor-maple-offline: FAIL — regenerated lock differs from committed (committed restored)", flush=True)
        return 1
    print(
        "vendor-maple-offline: OK — offline resolve reproduces the committed Cargo.lock byte-for-byte "
        f"({hashlib.sha256(regenerated).hexdigest()[:12]})",
        flush=True,
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
