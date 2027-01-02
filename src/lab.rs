use crate::{Cmyk, Color, ColorChannel, Hsl, Hsv, Rgb, Rgba};

/// CIE L*a*b* color using the D65 reference white and sRGB conversion.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lab {
    /// Lightness, conventionally from 0 to 100.
    pub l: f32,
    /// Green–red axis.
    pub a: f32,
    /// Blue–yellow axis.
    pub b: f32,
}

impl Lab {
    /// Construct a color from L*, a*, and b* components.
    pub fn new(l: f32, a: f32, b: f32) -> Self {
        Self { l, a, b }
    }
}

impl Color<f32> for Lab {
    fn as_slice(&self) -> &[f32] {
        // SAFETY: repr(C) lays out three consecutive f32 fields without padding.
        unsafe { std::slice::from_raw_parts((self as *const Self).cast::<f32>(), 3) }
    }
}

fn linearize(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn encode(v: f32) -> f32 {
    let v = if v <= 0.0031308 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    v.clamp(0.0, 1.0)
}

fn lab_f(t: f32) -> f32 {
    let d = 6.0 / 29.0;
    if t > d * d * d {
        t.cbrt()
    } else {
        t / (3.0 * d * d) + 4.0 / 29.0
    }
}

fn lab_inverse(t: f32) -> f32 {
    let d = 6.0 / 29.0;
    if t > d {
        t * t * t
    } else {
        3.0 * d * d * (t - 4.0 / 29.0)
    }
}

impl<T: ColorChannel> From<Rgb<T>> for Lab {
    fn from(rgb: Rgb<T>) -> Self {
        let r = linearize(rgb.r.convert());
        let g = linearize(rgb.g.convert());
        let b = linearize(rgb.b.convert());
        let x = lab_f((0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047);
        let y = lab_f(0.2126729 * r + 0.7151522 * g + 0.0721750 * b);
        let z = lab_f((0.0193339 * r + 0.119_192 * g + 0.9503041 * b) / 1.08883);
        Self::new(116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z))
    }
}

impl<T: ColorChannel> From<Lab> for Rgb<T> {
    fn from(lab: Lab) -> Self {
        let y = (lab.l + 16.0) / 116.0;
        let x = 0.95047 * lab_inverse(y + lab.a / 500.0);
        let z = 1.08883 * lab_inverse(y - lab.b / 200.0);
        let y = lab_inverse(y);
        let r = encode(3.2404542 * x - 1.5371385 * y - 0.4985314 * z);
        let g = encode(-0.969_266 * x + 1.8760108 * y + 0.0415560 * z);
        let b = encode(0.0556434 * x - 0.2040259 * y + 1.0572252 * z);
        Self::new(T::from_f32(r), T::from_f32(g), T::from_f32(b))
    }
}

impl<T: ColorChannel> From<Rgba<T>> for Lab {
    fn from(color: Rgba<T>) -> Self {
        Rgb::<T>::from(color).into()
    }
}

impl<T: ColorChannel> From<Lab> for Rgba<T> {
    fn from(color: Lab) -> Self {
        Rgb::<T>::from(color).into()
    }
}

impl From<Hsl> for Lab {
    fn from(color: Hsl) -> Self {
        Rgb::<f32>::from(color).into()
    }
}

impl From<Lab> for Hsl {
    fn from(color: Lab) -> Self {
        Rgb::<f32>::from(color).into()
    }
}

impl From<Hsv> for Lab {
    fn from(color: Hsv) -> Self {
        Rgb::<f32>::from(color).into()
    }
}

impl From<Lab> for Hsv {
    fn from(color: Lab) -> Self {
        Rgb::<f32>::from(color).into()
    }
}

impl From<Cmyk> for Lab {
    fn from(color: Cmyk) -> Self {
        Rgb::<f32>::from(color).into()
    }
}

impl From<Lab> for Cmyk {
    fn from(color: Lab) -> Self {
        Rgb::<f32>::from(color).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_red_matches_d65_lab() {
        let lab: Lab = Rgb::new(1.0_f32, 0.0, 0.0).into();
        assert!((lab.l - 53.2408).abs() < 0.01);
        assert!((lab.a - 80.0925).abs() < 0.01);
        assert!((lab.b - 67.2032).abs() < 0.01);
    }

    #[test]
    fn srgb_round_trips() {
        for rgb in [
            Rgb::new(0.0_f32, 0.0, 0.0),
            Rgb::new(1.0, 1.0, 1.0),
            Rgb::new(0.2, 0.5, 0.8),
        ] {
            let lab: Lab = rgb.into();
            let result: Rgb<f32> = lab.into();
            assert!((result.r - rgb.r).abs() < 0.0001);
            assert!((result.g - rgb.g).abs() < 0.0001);
            assert!((result.b - rgb.b).abs() < 0.0001);
        }
    }
}
