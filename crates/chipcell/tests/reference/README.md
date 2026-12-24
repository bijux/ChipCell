# Source comparison fixture

`original/` contains unmodified files from the supplied `ChipCell-main.zip`,
whose SHA-256 is `26ae2297ad4c033c359ded5311c162bba379487ff3a9f133869fe4036a3b1fb7`.
The supplied archive did not contain Git history; the archive hash identifies
the inspected input but does not independently establish authorship or an
upstream commit. The original notice identifies a babyLTE extraction revision,
not necessarily the revision of this ChipCell archive.

The files are GPL-3.0-or-later. The original notice is retained in `original/`;
its relative links describe the supplied source tree, not this fixture layout.
`original/SHA256SUMS` records the copied file bytes. The test verifies its
complete expected inventory and hashes before compiling; this detects fixture
drift but does not independently authenticate the manifest. `original_driver.c` is a
host-only comparison harness. The test compiles it with the available C compiler
and writes its executable under the repository's `artifacts/` directory.
