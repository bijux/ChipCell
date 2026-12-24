use chipcell::lte::random_access::encode_response;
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
fn supplied_c_source_matches_ported_behaviors_with_documented_exception() {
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
    assert_eq!(lines.next(), None);
}
