# Source provenance

ChipCell is a Rust rewrite informed by the supplied ChipCell firmware, a standalone
extraction of the author's babyLTE experiments at revision
`12fdb501db5fb23a827743861d267c279c21087c`. That firmware is licensed under
GPL-3.0-or-later and attributes radio calibration work to ESPARGOS/esp-sdr and
waveform generation to srsRAN 4G. Further source-specific notices and third-party
licenses must accompany any material incorporated from those sources.

This repository is licensed under GPL-3.0-or-later; see [LICENSE](LICENSE).

The control-plane reassembly uses [zeroize 1.9.2](https://docs.rs/crate/zeroize/1.9.2),
licensed under Apache-2.0 OR MIT. Its own license terms apply.
