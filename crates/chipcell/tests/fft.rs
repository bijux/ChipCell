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
