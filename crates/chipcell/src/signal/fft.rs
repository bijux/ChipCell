//! Forward, unnormalized 128-point complex discrete Fourier transform.

/// A complex IQ sample.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex {
    pub re: f32,
    pub im: f32,
}

#[allow(clippy::excessive_precision, clippy::approx_constant)]
const TWIDDLES: [Complex; 64] = [
    Complex {
        re: 1.000000000e+00_f32,
        im: -0.000000000e+00_f32,
    },
    Complex {
        re: 9.987954562e-01_f32,
        im: -4.906767433e-02_f32,
    },
    Complex {
        re: 9.951847267e-01_f32,
        im: -9.801714033e-02_f32,
    },
    Complex {
        re: 9.891765100e-01_f32,
        im: -1.467304745e-01_f32,
    },
    Complex {
        re: 9.807852804e-01_f32,
        im: -1.950903220e-01_f32,
    },
    Complex {
        re: 9.700312532e-01_f32,
        im: -2.429801799e-01_f32,
    },
    Complex {
        re: 9.569403357e-01_f32,
        im: -2.902846773e-01_f32,
    },
    Complex {
        re: 9.415440652e-01_f32,
        im: -3.368898534e-01_f32,
    },
    Complex {
        re: 9.238795325e-01_f32,
        im: -3.826834324e-01_f32,
    },
    Complex {
        re: 9.039892931e-01_f32,
        im: -4.275550934e-01_f32,
    },
    Complex {
        re: 8.819212643e-01_f32,
        im: -4.713967368e-01_f32,
    },
    Complex {
        re: 8.577286100e-01_f32,
        im: -5.141027442e-01_f32,
    },
    Complex {
        re: 8.314696123e-01_f32,
        im: -5.555702330e-01_f32,
    },
    Complex {
        re: 8.032075315e-01_f32,
        im: -5.956993045e-01_f32,
    },
    Complex {
        re: 7.730104534e-01_f32,
        im: -6.343932842e-01_f32,
    },
    Complex {
        re: 7.409511254e-01_f32,
        im: -6.715589548e-01_f32,
    },
    Complex {
        re: 7.071067812e-01_f32,
        im: -7.071067812e-01_f32,
    },
    Complex {
        re: 6.715589548e-01_f32,
        im: -7.409511254e-01_f32,
    },
    Complex {
        re: 6.343932842e-01_f32,
        im: -7.730104534e-01_f32,
    },
    Complex {
        re: 5.956993045e-01_f32,
        im: -8.032075315e-01_f32,
    },
    Complex {
        re: 5.555702330e-01_f32,
        im: -8.314696123e-01_f32,
    },
    Complex {
        re: 5.141027442e-01_f32,
        im: -8.577286100e-01_f32,
    },
    Complex {
        re: 4.713967368e-01_f32,
        im: -8.819212643e-01_f32,
    },
    Complex {
        re: 4.275550934e-01_f32,
        im: -9.039892931e-01_f32,
    },
    Complex {
        re: 3.826834324e-01_f32,
        im: -9.238795325e-01_f32,
    },
    Complex {
        re: 3.368898534e-01_f32,
        im: -9.415440652e-01_f32,
    },
    Complex {
        re: 2.902846773e-01_f32,
        im: -9.569403357e-01_f32,
    },
    Complex {
        re: 2.429801799e-01_f32,
        im: -9.700312532e-01_f32,
    },
    Complex {
        re: 1.950903220e-01_f32,
        im: -9.807852804e-01_f32,
    },
    Complex {
        re: 1.467304745e-01_f32,
        im: -9.891765100e-01_f32,
    },
    Complex {
        re: 9.801714033e-02_f32,
        im: -9.951847267e-01_f32,
    },
    Complex {
        re: 4.906767433e-02_f32,
        im: -9.987954562e-01_f32,
    },
    Complex {
        re: 6.123233996e-17_f32,
        im: -1.000000000e+00_f32,
    },
    Complex {
        re: -4.906767433e-02_f32,
        im: -9.987954562e-01_f32,
    },
    Complex {
        re: -9.801714033e-02_f32,
        im: -9.951847267e-01_f32,
    },
    Complex {
        re: -1.467304745e-01_f32,
        im: -9.891765100e-01_f32,
    },
    Complex {
        re: -1.950903220e-01_f32,
        im: -9.807852804e-01_f32,
    },
    Complex {
        re: -2.429801799e-01_f32,
        im: -9.700312532e-01_f32,
    },
    Complex {
        re: -2.902846773e-01_f32,
        im: -9.569403357e-01_f32,
    },
    Complex {
        re: -3.368898534e-01_f32,
        im: -9.415440652e-01_f32,
    },
    Complex {
        re: -3.826834324e-01_f32,
        im: -9.238795325e-01_f32,
    },
    Complex {
        re: -4.275550934e-01_f32,
        im: -9.039892931e-01_f32,
    },
    Complex {
        re: -4.713967368e-01_f32,
        im: -8.819212643e-01_f32,
    },
    Complex {
        re: -5.141027442e-01_f32,
        im: -8.577286100e-01_f32,
    },
    Complex {
        re: -5.555702330e-01_f32,
        im: -8.314696123e-01_f32,
    },
    Complex {
        re: -5.956993045e-01_f32,
        im: -8.032075315e-01_f32,
    },
    Complex {
        re: -6.343932842e-01_f32,
        im: -7.730104534e-01_f32,
    },
    Complex {
        re: -6.715589548e-01_f32,
        im: -7.409511254e-01_f32,
    },
    Complex {
        re: -7.071067812e-01_f32,
        im: -7.071067812e-01_f32,
    },
    Complex {
        re: -7.409511254e-01_f32,
        im: -6.715589548e-01_f32,
    },
    Complex {
        re: -7.730104534e-01_f32,
        im: -6.343932842e-01_f32,
    },
    Complex {
        re: -8.032075315e-01_f32,
        im: -5.956993045e-01_f32,
    },
    Complex {
        re: -8.314696123e-01_f32,
        im: -5.555702330e-01_f32,
    },
    Complex {
        re: -8.577286100e-01_f32,
        im: -5.141027442e-01_f32,
    },
    Complex {
        re: -8.819212643e-01_f32,
        im: -4.713967368e-01_f32,
    },
    Complex {
        re: -9.039892931e-01_f32,
        im: -4.275550934e-01_f32,
    },
    Complex {
        re: -9.238795325e-01_f32,
        im: -3.826834324e-01_f32,
    },
    Complex {
        re: -9.415440652e-01_f32,
        im: -3.368898534e-01_f32,
    },
    Complex {
        re: -9.569403357e-01_f32,
        im: -2.902846773e-01_f32,
    },
    Complex {
        re: -9.700312532e-01_f32,
        im: -2.429801799e-01_f32,
    },
    Complex {
        re: -9.807852804e-01_f32,
        im: -1.950903220e-01_f32,
    },
    Complex {
        re: -9.891765100e-01_f32,
        im: -1.467304745e-01_f32,
    },
    Complex {
        re: -9.951847267e-01_f32,
        im: -9.801714033e-02_f32,
    },
    Complex {
        re: -9.987954562e-01_f32,
        im: -4.906767433e-02_f32,
    },
];

/// Computes a forward FFT in place, with natural-order inputs and outputs.
///
/// The transform uses the negative-exponent convention and no normalization.
/// Floating-point results are approximate; hardware timing is not yet validated.
pub fn forward_128(samples: &mut [Complex; 128]) {
    for i in 0_usize..128 {
        let j = i.reverse_bits() >> (usize::BITS - 7);
        if i < j {
            samples.swap(i, j);
        }
    }
    let mut width = 2;
    while width <= 128 {
        let half = width / 2;
        for base in (0..128).step_by(width) {
            for j in 0..half {
                let a = samples[base + j];
                let b = samples[base + j + half];
                let w = TWIDDLES[j * (128 / width)];
                let t = Complex {
                    re: b.re * w.re - b.im * w.im,
                    im: b.re * w.im + b.im * w.re,
                };
                samples[base + j] = Complex {
                    re: a.re + t.re,
                    im: a.im + t.im,
                };
                samples[base + j + half] = Complex {
                    re: a.re - t.re,
                    im: a.im - t.im,
                };
            }
        }
        width *= 2;
    }
}
