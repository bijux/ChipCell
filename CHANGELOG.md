# Changelog

Repository changes are recorded by pull request, newest merge first.

### [#13](https://github.com/bijux/ChipCell/pull/13) — reassemble control-plane segments

- Reassemble a bounded source-compatible control-plane subset and extract setup-complete NAS data.
- Compare selected sequences with C and zeroize owned buffers; target and handset behavior remain unverified.

### [#12](https://github.com/bijux/ChipCell/pull/12) — classify LAN ingress to the handset

- Port the fixed pre-NAPT handset destination decision and report incomplete headers separately.
- IPv4 validation, packet ownership, NAPT, and Ethernet integration remain unimplemented.

### [#11](https://github.com/bijux/ChipCell/pull/11) — compare FFT across input scales

- Compare 25 deterministic FFT inputs against the supplied C source and a direct DFT.
- The finite host sample does not establish target timing or an error bound for all inputs.

### [#10](https://github.com/bijux/ChipCell/pull/10) — validate saved carrier calibration

- Validate fixed-carrier holdover records and compare selected inputs with the supplied C implementation.
- Record age, device persistence, RF interlocks, and target calibration remain unverified.

### [#9](https://github.com/bijux/ChipCell/pull/9) — parse uplink MAC metadata

- Extract supported service-data and buffer-status metadata without retaining payload bytes.
- Compare structured and deterministic host inputs with the supplied C parser; receiver and handset integration remain unverified.

### [#8](https://github.com/bijux/ChipCell/pull/8) — answer local DNS queries

- Port the fixed laboratory DNS responder and preserve buffers on rejected requests.
- Compare six host cases with the supplied C source; gateway integration remains unverified.

### [#7](https://github.com/bijux/ChipCell/pull/7) — record source parity evidence

- Map the supplied firmware subsystems to Rust implementation status and verification gaps.
- Compare selected Rust behavior with a recorded copy of the C source; target and end-to-end parity remain unverified.

### [#6](https://github.com/bijux/ChipCell/pull/6) — validate startup calibration records

- Port the single-use startup marker and calibration record checks to Rust.
- Reject invalid port and resource-block counts; frequency-profile checks and hardware transmit interlocks remain unimplemented.

### [#5](https://github.com/bijux/ChipCell/pull/5) — encode fixed random access responses

- Encode the laboratory grant and reject out-of-profile parameters in safe Rust.
- Compare selected cases with the supplied C source; handset interoperability remains unverified.

### [#4](https://github.com/bijux/ChipCell/pull/4) — verify Rust workspace on supported toolchains

- Run formatting, Clippy, and tests on the minimum supported and stable Rust toolchains.
- The repository-owned gate remains in use until the shared standards interface is available and verified.

### [#3](https://github.com/bijux/ChipCell/pull/3) — port radio airtime counter arithmetic

- Implement wrap-safe half-frame reconstruction and exclusive deadlines.
- Validate selected boundary cases and deterministic counter pairs on the host; target timing remains unverified.

### [#2](https://github.com/bijux/ChipCell/pull/2) — validate Fourier transform properties

- Test the impulse response, complex tone bin, and Parseval energy scaling.
- The selected host fixtures do not establish ESP32-S31 timing or a general error bound.

### [#1](https://github.com/bijux/ChipCell/pull/1) — establish the Rust workspace

- Introduce the `chipcell` and `chipcell-dev` crates under GPL-3.0-or-later.
- Implement a portable 128-point FFT and compare its output with a direct DFT.
- Firmware operation and ESP32-S31 timing remain unverified; publication is disabled.
