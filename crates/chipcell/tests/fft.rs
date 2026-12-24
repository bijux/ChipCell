use chipcell::signal::fft::{forward_128, Complex};
use std::f64::consts::TAU;

#[test]
fn matches_direct_dft_for_complex_signal() {
    let input = core::array::from_fn::<_, 128, _>(|i| Complex {
        re: ((i * 37 % 101) as f32 - 50.0) / 19.0,
        im: ((i * 29 % 97) as f32 - 48.0) / 23.0,
    });
    let mut actual = input;
    forward_128(&mut actual);
    for (k, sample) in actual.iter().enumerate() {
        let (mut re, mut im) = (0.0, 0.0);
        for (n, x) in input.iter().enumerate() {
            let angle = -TAU * (k * n) as f64 / 128.0;
            re += f64::from(x.re) * angle.cos() - f64::from(x.im) * angle.sin();
            im += f64::from(x.re) * angle.sin() + f64::from(x.im) * angle.cos();
        }
        assert!((f64::from(sample.re) - re).abs() < 0.0001, "bin {k} real");
        assert!(
            (f64::from(sample.im) - im).abs() < 0.0001,
            "bin {k} imaginary"
        );
    }
}

#[test]
fn impulse_has_constant_spectrum() {
    let mut input = [Complex::default(); 128];
    input[0] = Complex { re: 1.0, im: 0.0 };
    forward_128(&mut input);
    for sample in input {
        assert!((sample.re - 1.0).abs() < 1.0e-6);
        assert!(sample.im.abs() < 1.0e-6);
    }
}

#[test]
fn positive_complex_tone_concentrates_in_expected_bin() {
    let frequency = 17;
    let mut input = core::array::from_fn(|n| {
        let angle = TAU * (frequency * n) as f64 / 128.0;
        Complex {
            re: angle.cos() as f32,
            im: angle.sin() as f32,
        }
    });
    forward_128(&mut input);
    for (bin, sample) in input.iter().enumerate() {
        let expected = if bin == frequency { 128.0 } else { 0.0 };
        assert!((sample.re - expected).abs() < 1.0e-4, "bin {bin} real");
        assert!(sample.im.abs() < 1.0e-4, "bin {bin} imaginary");
    }
}

#[test]
fn forward_transform_obeys_parseval_scaling() {
    let mut input = core::array::from_fn(|i| Complex {
        re: ((i * 11 % 47) as f32 - 23.0) / 7.0,
        im: ((i * 23 % 53) as f32 - 26.0) / 9.0,
    });
    let energy = |samples: &[Complex; 128]| -> f64 {
        samples
            .iter()
            .map(|s| f64::from(s.re).powi(2) + f64::from(s.im).powi(2))
            .sum()
    };
    let before = energy(&input);
    forward_128(&mut input);
    let after = energy(&input) / 128.0;
    assert!(
        (after - before).abs() / before < 1.0e-6,
        "before={before} after={after}"
    );
}
