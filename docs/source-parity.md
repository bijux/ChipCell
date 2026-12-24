# Source parity and implementation evidence

This matrix compares the supplied `ChipCell-main.zip` C firmware with this Rust
repository. It is a scope and evidence record, not a claim that the Rust project
is a functioning base station. The supplied archive has SHA-256
`26ae2297ad4c033c359ded5311c162bba379487ff3a9f133869fe4036a3b1fb7`.
The archive has no Git history. Its notice identifies a babyLTE extraction
revision, but does not establish the revision of the archive itself. The
reference files and their checksums are described in
[the comparison fixture](../crates/chipcell/tests/reference/README.md).

**Status meanings:** *partial* means a subset has Rust code; *missing* means no
corresponding Rust implementation has been identified. The evidence column
states what was exercised, not a guarantee over untested inputs or hardware.

| Source responsibility | Supplied source paths | Rust status and evidence | Remaining work for parity or intentional improvement |
| --- | --- | --- | --- |
| Boot sequence and RF policy | `main/main.c`, `main/startup.h`, `main/holdover.h` | Partial: `radio/startup.rs` compares six selected startup cases against C; one intentional difference rejects invalid resource-block counts. Unit tests separately reject invalid port counts. `radio/holdover.rs` compares 11 boundary cases and 8,002 deterministic frequency inputs with the supplied C check; C accepted 813 and rejected 7,200 of these inputs. | Implement boot orchestration, persistence, reference-age policy, and independently enforced RF interlocks; validate actual frequency measurements on the target. The startup check alone does not qualify frequency against a cell profile. |
| Calibration and reference receiver | `main/cal.c`, `main/cal_radio.c`, `radio/rx_pll_cal.h`, `radio/rf_profile.c` | Missing. | Port measurement, filtering, correction, PLL setup, fault paths, and target timing. Validate against captured inputs and independent measurements. |
| 128-point receive FFT | `main/fft128.c` | Partial: `signal/fft.rs` is compared with C on one original input and 25 additional inputs spanning five scales from `1e-6` to `1e6`; the 25 inputs also use a direct DFT reference. Comparisons use per-component absolute tolerances scaled by input amplitude; analytic fixtures run on the host. | Compare broader dynamic ranges and captured signals; characterize rounding and measure latency on the ESP32-S31. The Rust and C algorithms use different radix schedules. |
| Half-frame counters and deadlines | `main/airtime.h`, `main/prach_radio.h`, `main/radio.c` | Partial: `radio/timing.rs` compares 10,000 deterministic C inputs using windows below 12,000 half-frames. Rust rejects excessively large deadline windows. | Port hardware scheduling and buffer ownership, and test deadline behavior under actual interrupts and wraparound. |
| Random access response MAC bytes | `main/rar.h` | Partial: `lte/random_access.rs` is compared with C for every preamble and timing advance with one deterministically selected identifier per pair. Invalid boundary inputs are tested separately. | Verify other identifiers and independent protocol vectors; integrate scheduling and waveform generation. This is a fixed laboratory grant, not a general LTE encoder. |
| PRACH detection and response waveform | `main/prach.c`, `main/prach_radio.h`, `main/rar_tx.c` | Missing apart from the MAC bytes above. | Port capture, correlation, fixed grant coding, waveform rendering, buffer handoff, and deadline behavior. |
| Downlink waveform and PBCH | `main/replay.c`, `main/waveform/`, `radio/rf_copy.S` | Missing. | Port playback, frame overlays, interpolation and correction. Establish table provenance, regeneration and validation; the source notice says offline generators are not included. Verify timing on the target. |
| Uplink receiver and feedback | `main/msg3.c`, `main/sr.c`, `main/first_ul.h`, `main/iq_pipe.c` | Partial: `lte/uplink.rs` parses selected MAC metadata and is compared with the supplied C parser on five structured and 10,000 deterministic seven-byte host inputs; the C parser accepted 158 and rejected 9,847 of those 10,005 inputs. | Port sampling, demodulation, grant handling, CRC and feedback with known inputs and fault cases; measure target deadlines. The comparison does not establish full MAC conformance. |
| RRC, MAC and link processing | `main/connection.c`, `main/access.h`, `main/bearer.c` | Partial: `lte/connection.rs` handles bounded reassembly and setup-complete NAS extraction. Selected valid, resumed-sequence, duplicate, gap and invalid-padding sequences plus 5,000 deterministic single raw segments are compared with C. The C sample returned 2,468 more, 2,026 invalid and 506 gap results; no random case completed. Rust preserves reassembled bytes on failed unpack, resets the channel on clear, and does not bind it on an invalid segment. | Port remaining state transitions, fragmentation, acknowledgements and data bearer processing; validate with independent protocol vectors and replay. |
| Subscriber provisioning and EPS | `main/subscriber.c`, `main/eps.c`, `main/eps_crypto.c` | Missing. | Port provisioning, state machines and use of established cryptographic libraries; validate interoperability and protect subscriber secrets. |
| Local gateway, DNS and page | `main/gateway.c`, `main/local_dns.h`, `main/page.c`, `main/ip_filter.h` | Partial: `network/local_dns.rs` is compared with the C responder on six host cases; separate tests cover truncation and insufficient capacity. Rust preserves the buffer on insufficient capacity, unlike the source. `network/ingress.rs` compares first-segment decisions with the C hook on 10,000 deterministic inputs; the C hook dropped 2,560 and passed 7,440. Rust reports incomplete headers separately rather than treating them as a pass. | Integrate the policy with packet ownership and NAPT; port packet boundaries and other services; test wider malformed and fragmented input plus an end-to-end handset request. |
| Ethernet forwarding | `main/ethernet.c`, `main/gateway.c` | Missing. | Port the optional board-specific forwarding mode and verify its separate network and reliability behavior. |
| S31 RF and memory operations | `radio/`, `main/radio.c`, `main/iq_lanes.bsasm` | Missing. | Integrate the pinned vendor SDK, clocks, RF controls, low-level memory operations and dual-core handoffs; validate on the specified board in an authorized shielded lab. |
| Build and firmware artifacts | `CMakeLists.txt`, `main/CMakeLists.txt`, `sdkconfig.defaults`, `partitions.csv` | Missing embedded build. Host Rust formatting, Clippy and tests run on Rust 1.88.0 and stable. | Establish the target toolchain and compatible ESP-IDF integration, reproducible firmware build, target tests and documented flash procedure. |
| Rust and container releases | No equivalent Rust or GHCR release in the supplied firmware. | Both Rust crates are marked non-publishable; GHCR packaging is absent. | Define package contents and ownership, verify dry runs and image behavior, and enable manually dispatched publication only after acceptance. |

## Repeating host comparisons

Run `make check` from the repository root with Rust, Python 3, a C compiler named
`cc` (or set `CC` to its executable), and the usual C math library available. The
integration test compiles the recorded C fixture into `artifacts/source-parity/`
and compares its output with the Rust functions. It does not require a board or
transmit radio signals. Passing this test does not prove standards compliance,
performance equivalence, source authenticity, or end-to-end phone behavior.

For an end-to-end claim, use a clean target build and the documented hardware,
SDK revision, lab isolation, calibration, test USIM, and phone. Record failed
as well as successful starts and requests, the exact firmware and source
revisions, and independently measured RF behavior. The source's reported phone
results are not evidence for the Rust implementation.
