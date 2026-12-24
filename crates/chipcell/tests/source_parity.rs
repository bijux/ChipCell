use chipcell::lte::random_access::encode_response;
use chipcell::lte::uplink::parse;
use chipcell::network::ingress::{classify_handset_destination, IngressDecision};
use chipcell::network::local_dns::respond;
use chipcell::radio::holdover::{Holdover, LAB_CARRIER_HZ};
use chipcell::radio::startup::{BootPath, BootRecord};
use chipcell::radio::timing::{airtime_deadline, before_deadline, reconstruct_half};
use chipcell::signal::fft::{forward_128, Complex};
use std::path::PathBuf;
use std::process::Command;

fn reference_output() -> String {
    let crate_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repository = crate_root.parent().unwrap().parent().unwrap();
    let reference = crate_root.join("tests/reference");
    let verification = Command::new("python3")
        .arg(reference.join("verify.py"))
        .output()
        .expect("python3 is required to verify the source fixture");
    assert!(
        verification.status.success(),
        "reference verification failed: {}",
        String::from_utf8_lossy(&verification.stderr)
    );
    let output_dir = repository.join("artifacts/source-parity");
    std::fs::create_dir_all(&output_dir).unwrap();
    let executable = output_dir.join(format!("original-{}", std::process::id()));
    let compiler = std::env::var_os("CC").unwrap_or_else(|| "cc".into());
    let compile = Command::new(compiler)
        .arg("-std=c11")
        .arg("-O2")
        .arg(reference.join("original_driver.c"))
        .arg(reference.join("original/fft128.c"))
        .arg("-lm")
        .arg("-o")
        .arg(&executable)
        .output()
        .expect("a C compiler is required for source-parity tests");
    assert!(
        compile.status.success(),
        "C reference build failed: {}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let run = Command::new(executable).output().expect("run C reference");
    assert!(
        run.status.success(),
        "C reference failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8(run.stdout).unwrap()
}

fn record() -> BootRecord {
    let mut r = BootRecord {
        magic: 0x4343_5031,
        check: 0,
        reference_khz: 2_330_000,
        pci: 42,
        resource_blocks: 25,
        ports: 1,
        offset_tenths_hz: -25,
        spread_tenths_hz: 10,
        tx_offset_hz: -200,
    };
    r.check = r.checksum();
    r
}

#[test]
fn supplied_c_source_matches_ported_behaviors_with_documented_differences() {
    let output = reference_output();
    let mut lines = output.lines();
    for preamble in 0..64_u8 {
        for advance in 0..=1282_u16 {
            let id = ((u32::from(preamble) * 1283 + u32::from(advance)) % 65523 + 1) as u16;
            let actual = encode_response(preamble, advance, id).unwrap();
            let expected = format!(
                "R {}",
                actual
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            );
            assert_eq!(
                lines.next(),
                Some(expected.as_str()),
                "preamble={preamble} advance={advance} identifier={id}"
            );
        }
    }
    let mut state = 0x9e37_79b9_u32;
    for _ in 0..10_000 {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let last = state;
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let word = state;
        let end = airtime_deadline(last, state % 12_000).unwrap();
        let expected = format!(
            "T {} {} {}",
            reconstruct_half(last, word),
            end,
            u8::from(before_deadline(last, end))
        );
        assert_eq!(lines.next(), Some(expected.as_str()));
    }
    for case in 0..6 {
        let mut r = record();
        let (mut cold, mut restart, mut lab) = (false, true, true);
        match case {
            1 => lab = false,
            2 => restart = false,
            3 => {
                cold = true;
                r.check ^= 1;
            }
            4 => {
                r.tx_offset_hz = 1;
                r.check = r.checksum();
            }
            5 => {
                r.resource_blocks = 0;
                r.check = r.checksum();
            }
            _ => {}
        }
        let check = r.checksum();
        let actual_path = r.consume(cold, restart, lab);
        let source_path = match actual_path {
            BootPath::Stop => 0,
            BootPath::Measure => 1,
            BootPath::Transmit => 2,
            BootPath::DryRun => 3,
        };
        // The Rust port intentionally rejects the invalid resource-block count.
        let source_path = if case == 5 {
            assert_eq!(actual_path, BootPath::Stop);
            2
        } else {
            source_path
        };
        let expected = format!("B {check:08x} {source_path} {}", r.magic);
        assert_eq!(lines.next(), Some(expected.as_str()), "startup case {case}");
    }
    let mut samples = core::array::from_fn(|i| Complex {
        re: ((i * 37 % 101) as f32 - 50.0) / 19.0,
        im: ((i * 29 % 97) as f32 - 48.0) / 23.0,
    });
    forward_128(&mut samples);
    for (bin, actual) in samples.iter().enumerate() {
        let fields: Vec<_> = lines.next().unwrap().split_whitespace().collect();
        assert_eq!(fields.len(), 3);
        assert_eq!(fields[0], "F");
        let re: f32 = fields[1].parse().unwrap();
        let im: f32 = fields[2].parse().unwrap();
        assert!((actual.re - re).abs() < 1.0e-4, "real bin {bin}");
        assert!((actual.im - im).abs() < 1.0e-4, "imaginary bin {bin}");
    }
    for shape in 0..5 {
        for scale in [0.000_001_f32, 0.001, 1.0, 1000.0, 1_000_000.0] {
            let input = core::array::from_fn::<_, 128, _>(|i| Complex {
                re: (((i * 37 + shape * 17) % 101) as f32 - 50.0) / 19.0 * scale,
                im: (((i * 29 + shape * 11) % 97) as f32 - 48.0) / 23.0 * scale,
            });
            let mut actual = input;
            forward_128(&mut actual);
            let tolerance = f64::from(scale) * 1.0e-4;
            for (bin, sample) in actual.iter().enumerate() {
                let fields: Vec<_> = lines.next().unwrap().split_whitespace().collect();
                assert_eq!(fields.len(), 3);
                assert_eq!(fields[0], "F");
                let reference_re: f64 = fields[1].parse().unwrap();
                let reference_im: f64 = fields[2].parse().unwrap();
                assert!(
                    (f64::from(sample.re) - reference_re).abs() < tolerance,
                    "C real: shape {shape}, scale {scale}, bin {bin}"
                );
                assert!(
                    (f64::from(sample.im) - reference_im).abs() < tolerance,
                    "C imaginary: shape {shape}, scale {scale}, bin {bin}"
                );
                let (mut direct_re, mut direct_im) = (0.0, 0.0);
                for (n, x) in input.iter().enumerate() {
                    let angle = -std::f64::consts::TAU * (bin * n) as f64 / 128.0;
                    direct_re += f64::from(x.re) * angle.cos() - f64::from(x.im) * angle.sin();
                    direct_im += f64::from(x.re) * angle.sin() + f64::from(x.im) * angle.cos();
                }
                assert!(
                    (f64::from(sample.re) - direct_re).abs() < tolerance,
                    "DFT real: shape {shape}, scale {scale}, bin {bin}"
                );
                assert!(
                    (f64::from(sample.im) - direct_im).abs() < tolerance,
                    "DFT imaginary: shape {shape}, scale {scale}, bin {bin}"
                );
            }
        }
    }
    for case in 0..6 {
        let name: &[u8] = match case {
            1 => b"\x08CHIPCELL\x04TEST\0",
            2 => b"\x07example\x04test\0",
            _ => b"\x08chipcell\x04test\0",
        };
        let mut message = vec![0_u8; 80];
        message[..6].copy_from_slice(&[0x12, 0x34, 1, 0, 0, 1]);
        message[12..12 + name.len()].copy_from_slice(name);
        let length = 12 + name.len() + 4;
        message[length - 3] = if case == 3 { 28 } else { 1 };
        message[length - 1] = 1;
        if case == 4 {
            message[12] = 0xc0;
        }
        let before = message.clone();
        let capacity = if case == 5 { length } else { message.len() };
        let result = respond(&mut message[..capacity], length).unwrap_or(0);
        let rust_changed = message != before;
        // The C source mutates the header before detecting insufficient capacity;
        // the Rust responder deliberately leaves the message unchanged.
        let source_changed = if case == 5 {
            assert!(!rust_changed);
            true
        } else {
            rust_changed
        };
        let mut expected = format!("D {result} {}", u8::from(source_changed));
        for byte in &message[..result] {
            expected.push_str(&format!(" {byte:02x}"));
        }
        assert_eq!(lines.next(), Some(expected.as_str()), "DNS case {case}");
    }
    let examples = [
        [1, 0x80, 0, 0, 1, 2, 3],
        [0x3d, 31, 0x4a, 0, 0, 0, 0],
        [0x3e, 31, 0x82, 0xa0, 0, 0, 0],
        [0x21, 3, 31, 0x80, 0, 0, 0],
        [0xc1, 0, 0, 0, 0, 0, 0],
    ];
    let mut state = 0x6d2b_79f5_u32;
    for index in 0..10_005 {
        let block = if index < examples.len() {
            examples[index]
        } else {
            core::array::from_fn(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (state >> 24) as u8
            })
        };
        let actual = parse(&block);
        let (mut bsr, mut group, mut bsr_index, mut size, mut offset, mut lcid, mut amd, mut drb) =
            (0, 0, 0, 0, 0, 0, 0, 0);
        if let Some(metadata) = actual {
            if let Some(status) = metadata.buffer_status {
                bsr = 1;
                group = status.group;
                bsr_index = status.index;
                drb = status.data_bearer_index;
            }
            if let Some(data) = metadata.service_data {
                size = data.length;
                offset = data.offset;
                lcid = data.logical_channel;
                amd = u8::from(data.first_amd);
            }
        }
        let expected = format!(
            "U {} {bsr} {group} {bsr_index} {size} {offset} {lcid} {amd} {drb}",
            u8::from(actual.is_some())
        );
        assert_eq!(
            lines.next(),
            Some(expected.as_str()),
            "uplink fixture {index}: {block:?}"
        );
    }
    for case_id in 0..11 {
        let mut h = Holdover {
            version: 1,
            center_hz: LAB_CARRIER_HZ,
            reserved: 0,
            reference: record(),
        };
        h.reference.offset_tenths_hz = 0;
        h.reference.tx_offset_hz = 0;
        match case_id {
            1 => h.version = 2,
            2 => h.center_hz -= 1,
            3 => h.reserved = u32::MAX,
            4 => h.reference.resource_blocks = 0,
            5 => h.reference.ports = 0,
            7 | 8 => {
                h.reference.offset_tenths_hz = 186_400 + i32::from(case_id == 8);
                h.reference.tx_offset_hz = 20_000;
            }
            9 => {
                h.reference.offset_tenths_hz = -186_400;
                h.reference.tx_offset_hz = -20_000;
            }
            10 => h.reference.reference_khz = 2_624_600,
            _ => {}
        }
        h.reference.check = h.reference.checksum();
        if case_id == 6 {
            h.reference.check ^= 1;
        }
        let expected = format!("H {} {}", u8::from(h.is_valid()), h.reference.magic);
        assert_eq!(
            lines.next(),
            Some(expected.as_str()),
            "holdover case {case_id}"
        );
    }
    for channel in 0..2 {
        for i in -2000..=2000 {
            let mut h = Holdover {
                version: 1,
                center_hz: LAB_CARRIER_HZ,
                reserved: 0,
                reference: record(),
            };
            h.reference.reference_khz = if channel == 0 { 2_330_000 } else { 2_624_600 };
            h.reference.offset_tenths_hz = i * 100;
            h.reference.tx_offset_hz = (h.reference.offset_tenths_hz / 2000) * 200;
            h.reference.check = h.reference.checksum();
            let expected = format!("H {} {}", u8::from(h.is_valid()), h.reference.magic);
            assert_eq!(
                lines.next(),
                Some(expected.as_str()),
                "holdover channel {channel} input {i}"
            );
        }
    }
    let mut state = 0x1234_abcd_u32;
    for i in 0..10_000 {
        let mut bytes: [u8; 40] = core::array::from_fn(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        });
        if i % 2 == 0 {
            bytes[16..20].copy_from_slice(&[172, 16, 0, 2]);
        }
        let length = i % 41;
        let decision = classify_handset_destination(&bytes[..length]);
        if length < 20 {
            assert_eq!(decision, IngressDecision::NeedHeader);
        }
        let dropped = match decision {
            IngressDecision::Drop => 1,
            IngressDecision::Pass => 0,
            IngressDecision::NeedHeader => {
                assert!(length < 20);
                0 // The source passes an incomplete first segment.
            }
        };
        let expected = format!("P {dropped} {dropped}");
        assert_eq!(lines.next(), Some(expected.as_str()), "ingress fixture {i}");
    }
    assert_eq!(lines.next(), None);
}
