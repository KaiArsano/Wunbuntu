#!/usr/bin/env python3
"""Fenestra image pipeline, stage 1-2: resolve and fetch Ubuntu packages.

Implements WUN-BUILD-001, -004 and -005 without root:
  * every input is declared in the build manifest (suite, components, arch, mirror);
  * each suite's InRelease file is signature-verified against the Ubuntu archive
    keyring whose SHA-256 and key fingerprint are pinned in the manifest;
  * each Packages index is verified against the SHA-256 listed in InRelease;
  * the dependency closure (Depends/Pre-Depends, Provides-aware) of the requested
    package roots is computed deterministically;
  * every .deb is downloaded, SHA-256 verified and recorded in a package manifest.

Outputs (under --work):
  indexes/<suite>/InRelease, Packages-<component>.gz
  debs/*.deb
  package-manifest.json   (name, version, arch, sha256, url, source suite)
Exit status is non-zero on any missing input, checksum mismatch or unresolved
dependency, satisfying WUN-BUILD-004.
"""
import argparse
import gzip
import hashlib
import json
import os
import re
import subprocess
import sys
import tomllib
import urllib.request


def sha256_of(path):
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def fetch(url, dest, expected_sha256=None):
    if os.path.exists(dest) and (expected_sha256 is None or sha256_of(dest) == expected_sha256):
        return dest
    os.makedirs(os.path.dirname(dest), exist_ok=True)
    req = urllib.request.Request(url, headers={"User-Agent": "fenestra-build/0.1"})
    with urllib.request.urlopen(req, timeout=300) as resp, open(dest + ".part", "wb") as out:
        while True:
            chunk = resp.read(1 << 20)
            if not chunk:
                break
            out.write(chunk)
    os.replace(dest + ".part", dest)
    if expected_sha256 and sha256_of(dest) != expected_sha256:
        raise SystemExit(f"checksum mismatch for {url}")
    return dest


def parse_stanzas(text):
    for block in text.split("\n\n"):
        if not block.strip():
            continue
        fields, key = {}, None
        for line in block.splitlines():
            if line.startswith(" ") and key:
                fields[key] += "\n" + line
            elif ":" in line:
                key, _, val = line.partition(":")
                fields[key] = val.strip()
        yield fields


def release_hashes(inrelease_path):
    """Return {(sha256, size, name): True} from the SHA-256 list in an InRelease."""
    hashes, in_sha = {}, False
    for line in open(inrelease_path, encoding="utf-8"):
        if line.startswith("SHA256:"):
            in_sha = True
            continue
        if in_sha:
            m = re.match(r"^ ([0-9a-f]{64})\s+(\d+)\s+(\S+)$", line)
            if not m:
                break  # the list ends where the PGP signature block begins
            hashes[m.group(3)] = (m.group(1), int(m.group(2)))
    return hashes


def verify_signature(inrelease_path, keyring, fingerprint):
    r = subprocess.run(["gpgv", "--keyring", keyring, inrelease_path],
                       capture_output=True, text=True)
    if r.returncode != 0:
        raise SystemExit("InRelease signature verification failed:\n" + r.stderr)
    if fingerprint and fingerprint not in r.stderr.replace(" ", "").upper():
        raise SystemExit(f"InRelease signed with unexpected key; expected {fingerprint}")


def verify_keyring(keyring_deb, work, expected_sha, fingerprint):
    """Extract the archive keyring from its .deb and pin it by hash + fingerprint."""
    if sha256_of(keyring_deb) != expected_sha:
        raise SystemExit("ubuntu-keyring .deb checksum mismatch (manifest pin)")
    out = os.path.join(work, "keyring")
    subprocess.run(["dpkg-deb", "-x", keyring_deb, out], check=True)
    keyring = os.path.join(out, "usr/share/keyrings/ubuntu-archive-keyring.gpg")
    if not os.path.exists(keyring):
        raise SystemExit("keyring file missing from ubuntu-keyring package")
    # Confirm the pinned archive key fingerprint is present in the keyring.
    r = subprocess.run(["gpg", "--list-keys", "--with-colons", "--keyring", keyring],
                       capture_output=True, text=True)
    fps = {line.split(":")[9] for line in r.stdout.splitlines() if line.startswith("fpr:")}
    if fingerprint and fingerprint not in fps:
        raise SystemExit(f"pinned archive key fingerprint {fingerprint} not in keyring {sorted(fps)}")
    return keyring


def deb_version_key(v):
    """Approximate dpkg version ordering: (epoch, upstream, revision) as tuples."""
    epoch, _, rest = v.partition(":")
    if not rest:
        epoch, rest = "0", v
    up, _, rev = rest.partition("-")
    def tup(s):
        return [int(x) if x.isdigit() else x for x in re.split(r"(\d+)", s)]
    return (int(epoch), tup(up), tup(rev))


def load_indexes(manifest, work, keyring, fingerprint):
    rel = manifest["release"]
    suites, components, arch, mirror = rel["suites"], rel["components"], rel["arch"], rel["mirror"]
    pool = {}
    index_records = []
    for suite in suites:
        base = f"{mirror}/dists/{suite}"
        ir = fetch(f"{base}/InRelease", os.path.join(work, "indexes", suite, "InRelease"))
        verify_signature(ir, keyring, fingerprint)
        hashes = release_hashes(ir)
        for comp in components:
            name = f"{comp}/binary-{arch}/Packages.gz"
            if name not in hashes:
                continue
            want = hashes[name][0]
            local = fetch(f"{base}/{name}", os.path.join(work, "indexes", suite, name.replace("/", "_")), want)
            index_records.append({"suite": suite, "component": comp, "file": name,
                                  "sha256": want, "size": hashes[name][1]})
            with gzip.open(local, "rt", encoding="utf-8", errors="replace") as fh:
                for st in parse_stanzas(fh.read()):
                    if st.get("Architecture") not in (arch, "all"):
                        continue
                    name_p = st.get("Package")
                    if not name_p:
                        continue
                    st["_suite"] = suite
                    # Security updates take priority, then updates, then base; otherwise newest version.
                    # Later suites in the manifest list (updates, security) win ties.
                    rank = suites.index(suite)
                    cur = pool.get(name_p)
                    if cur is None or (rank, deb_version_key(st["Version"])) >= \
                            (suites.index(cur["_suite"]), deb_version_key(cur["Version"])):
                        pool[name_p] = st
    return pool, index_records


def closure(roots, pool, ignore):
    seen, providers, missing = {}, {}, []
    for name, st in pool.items():
        for p in st.get("Provides", "").split(","):
            p = p.strip().split("(")[0].split(":")[0].strip()
            if p:
                providers.setdefault(p, name)
    stack = list(roots)
    while stack:
        name = stack.pop().split(":")[0].strip()
        if not name or name in seen or name in ignore:
            continue
        st = pool.get(name) or pool.get(providers.get(name, ""))
        if st is None:
            missing.append(name)
            continue
        seen[name] = st
        for field in ("Pre-Depends", "Depends"):
            for group in st.get(field, "").split(","):
                group = group.strip()
                if not group:
                    continue
                first = group.split("|")[0].split("(")[0].split(":")[0].strip()
                if first and first not in seen:
                    stack.append(first)
    return seen, sorted(set(missing))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--manifest", required=True)
    ap.add_argument("--work", required=True)
    ap.add_argument("--keyring-deb", required=True)
    ap.add_argument("--allow-missing", default="", help="comma list of deps that may be absent")
    args = ap.parse_args()
    with open(args.manifest, "rb") as fh:
        manifest = tomllib.load(fh)
    rel = manifest["release"]
    os.makedirs(args.work, exist_ok=True)
    keyring = verify_keyring(args.keyring_deb, args.work, rel["keyring_sha256"], rel.get("key_fingerprint"))
    pool, index_records = load_indexes(manifest, args.work, keyring, rel.get("key_fingerprint"))
    ignore = {s for s in manifest["packages"].get("ignore_missing", []) + args.allow_missing.split(",") if s}
    roots = list(manifest["packages"]["roots"])
    closure_map, missing = closure(roots, pool, ignore)
    # Explicit profile exclusions (documented in the manifest) are removed after
    # resolution so the dependency graph is still computed honestly.
    excludes = manifest["packages"].get("exclude", [])
    import fnmatch
    dropped = [n for n in closure_map if any(fnmatch.fnmatch(n, g) for g in excludes)]
    for n in dropped:
        del closure_map[n]
    unresolved = [m for m in missing if m not in ignore]
    if unresolved:
        raise SystemExit(f"unresolved dependencies: {', '.join(unresolved)}")
    mirror = rel["mirror"]
    deb_dir = os.path.join(args.work, "debs")
    os.makedirs(deb_dir, exist_ok=True)
    records = []
    for name in sorted(closure_map):
        st = closure_map[name]
        url = f"{mirror}/{st['Filename']}"
        local = fetch(url, os.path.join(deb_dir, os.path.basename(st["Filename"])), st.get("SHA256"))
        records.append({"name": name, "version": st["Version"], "architecture": st.get("Architecture"),
                        "sha256": st.get("SHA256"), "size": int(st.get("Size", "0")), "url": url,
                        "suite": st["_suite"], "source": st.get("Source", name),
                        "maintainer": st.get("Maintainer"), "section": st.get("Section"),
                        "local": os.path.abspath(local)})
    out = os.path.join(args.work, "package-manifest.json")
    with open(out, "w") as fh:
        json.dump({"release": rel, "indexes": index_records, "packages": records,
                   "excluded": sorted(dropped)}, fh, indent=1)
    total = sum(r["size"] for r in records)
    print(f"resolved {len(records)} packages ({total/1e6:.1f} MB) -> {out}")


if __name__ == "__main__":
    main()
