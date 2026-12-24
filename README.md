# ChipCell

ChipCell is an early Rust rewrite of an experimental single-chip LTE base station.
The initial hardware target is the ESP32-S31-Function-CoreBoard-1 and the goal is
the original single-phone, local-page demonstration. Firmware, radio operation,
and interoperability have not yet been implemented or verified here.

The workspace contains `chipcell` for portable implementation and `chipcell-dev`
for repository development tooling. Neither package is ready for publication.

The source experiment was tested in an RF-shielded laboratory. Any future radio
transmission must be confined to an authorized, shielded setup.

## Development

Run `make check` for formatting, lint, and tests. Build outputs are kept under
`artifacts/`. Python 3 and a host C compiler are required for the source comparison tests.
See the [source parity matrix](docs/source-parity.md) for implementation status
and evidence, and [NOTICE](NOTICE.md) for source provenance and licensing.
