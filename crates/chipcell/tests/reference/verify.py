#!/usr/bin/env python3
"""Check the retained reference files against their recorded byte digests."""

import hashlib
from pathlib import Path

root = Path(__file__).resolve().parent / "original"
expected_names = {
    "rar.h", "airtime.h", "startup.h", "cal.h", "fft128.c", "fft128.h", "NOTICE.md", "local_dns.h", "first_ul.h", "holdover.h", "rf_channel.h", "ip_filter.h", "connection.h", "connection.c"
}
entries = {}
for line in (root / "SHA256SUMS").read_text(encoding="utf-8").splitlines():
    digest, name = line.split("  ", 1)
    if name not in expected_names or name in entries:
        raise SystemExit(f"unexpected or repeated reference file: {name}")
    entries[name] = digest
if set(entries) != expected_names:
    raise SystemExit("reference checksum inventory is incomplete")
for name, expected in entries.items():
    path = root / name
    if path.is_symlink() or not path.is_file():
        raise SystemExit(f"reference file is missing or is a symlink: {name}")
    observed = hashlib.sha256(path.read_bytes()).hexdigest()
    if observed != expected:
        raise SystemExit(f"reference checksum mismatch: {name}")
