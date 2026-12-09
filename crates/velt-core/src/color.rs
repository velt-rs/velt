//! Farben: sRGB (gamma-kodiert, wie CSS/Figma) mit OKLCH/OKLab als Design-Farbraum.
//!
//! OKLCH ist wahrnehmungsgleichmäßig: gleiche Helligkeit (L) sieht bei jedem Farbton
//! gleich hell aus. Deshalb bauen wir Themes in OKLCH und mischen/animieren in OKLab –
//! keine matschigen Grautöne beim Überblenden.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

#[inline]
fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

#[inline]
fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

fn oklab_to_linear(l: f32, a: f32, b: f32) -> [f32; 3] {
    let l_ = l + 0.396_337_78 * a + 0.215_803_76 * b;
    let m_ = l - 0.105_561_346 * a - 0.063_854_17 * b;
    let s_ = l - 0.089_484_18 * a - 1.291_485_5 * b;
    let (l3, m3, s3) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    [
        4.076_741_7 * l3 - 3.307_711_6 * m3 + 0.230_969_94 * s3,
        -1.268_438 * l3 + 2.609_757_4 * m3 - 0.341_319_38 * s3,
        -0.004_196_086_3 * l3 - 0.703_418_6 * m3 + 1.707_614_7 * s3,
    ]
}

fn linear_to_oklab(r: f32, g: f32, b: f32) -> [f32; 3] {
    let l = 0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b;
    let m = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b;
    let s = 0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b;
    let (l_, m_, s_) = (l.cbrt(), m.cbrt(), s.cbrt());
    [
        0.210_454_26 * l_ + 0.793_617_8 * m_ - 0.004_072_047 * s_,
        1.977_998_5 * l_ - 2.428_592_2 * m_ + 0.450_593_7 * s_,
        0.025_904_037 * l_ + 0.782_771_77 * m_ - 0.808_675_77 * s_,
    ]
}

impl Color {
    pub const TRANSPARENT: Color = Color::rgba(0.0, 0.0, 0.0, 0.0);
    pub const BLACK: Color = Color::rgba(0.0, 0.0, 0.0, 1.0);
    pub const WHITE: Color = Color::rgba(1.0, 1.0, 1.0, 1.0);

    #[inline]
    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    #[inline]
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// `Color::hex(0x7C5CFF)`
    pub const fn hex(rgb: u32) -> Self {
        Self {
            r: ((rgb >> 16) & 0xff) as f32 / 255.0,
            g: ((rgb >> 8) & 0xff) as f32 / 255.0,
            b: (rgb & 0xff) as f32 / 255.0,
            a: 1.0,
        }
    }

    /// `Color::hexa(0x7C5CFF80)`
    pub const fn hexa(rgba: u32) -> Self {
        Self {
            r: ((rgba >> 24) & 0xff) as f32 / 255.0,
            g: ((rgba >> 16) & 0xff) as f32 / 255.0,
            b: ((rgba >> 8) & 0xff) as f32 / 255.0,
            a: (rgba & 0xff) as f32 / 255.0,
        }
    }

    /// OKLCH: L 0..1, C 0..~0.37, h in Grad. Außerhalb von sRGB wird die Chroma
    /// sanft reduziert (Gamut-Mapping), statt hart abzuschneiden.
    pub fn oklch(l: f32, c: f32, h: f32) -> Self {
        Self::oklcha(l, c, h, 1.0)
    }

    pub fn oklcha(l: f32, c: f32, h: f32, alpha: f32) -> Self {
        let hr = h.to_radians();
        let (sin, cos) = hr.sin_cos();
        let in_gamut = |c: f32| {
            let lin = oklab_to_linear(l, c * cos, c * sin);
            lin.iter().all(|v| (-0.0001..=1.0001).contains(v))
        };
        let mut chroma = c;
        if !in_gamut(chroma) {
            let (mut lo, mut hi) = (0.0f32, c);
            for _ in 0..16 {
                let mid = (lo + hi) * 0.5;
                if in_gamut(mid) { lo = mid } else { hi = mid }
            }
            chroma = lo;
        }
        Self::from_oklab(l, chroma * cos, chroma * sin, alpha)
    }

    pub fn from_oklab(l: f32, a: f32, b: f32, alpha: f32) -> Self {
        let [r, g, bl] = oklab_to_linear(l, a, b);
        Color::rgba(
            linear_to_srgb(r.clamp(0.0, 1.0)),
            linear_to_srgb(g.clamp(0.0, 1.0)),
            linear_to_srgb(bl.clamp(0.0, 1.0)),
            alpha,
        )
    }

    /// (L, a, b)
    pub fn to_oklab(self) -> [f32; 3] {
        linear_to_oklab(srgb_to_linear(self.r), srgb_to_linear(self.g), srgb_to_linear(self.b))
    }

    /// (L, C, h°)
    pub fn to_oklch(self) -> [f32; 3] {
        let [l, a, b] = self.to_oklab();
        let c = (a * a + b * b).sqrt();
        let mut h = b.atan2(a).to_degrees();
        if h < 0.0 {
            h += 360.0;
        }
        [l, c, h]
    }

    #[inline]
    pub fn with_alpha(self, a: f32) -> Self {
        Color { a, ..self }
    }

    /// Multipliziert die Deckkraft.
    #[inline]
    pub fn fade(self, f: f32) -> Self {
        Color { a: self.a * f, ..self }
    }

    /// Mischt in OKLab mit vormultipliziertem Alpha (keine dunklen Säume bei Transparenz).
    pub fn mix(self, other: Color, t: f32) -> Color {
        if t <= 0.0 {
            return self;
        }
        if t >= 1.0 {
            return other;
        }
        let a = self.to_premul_oklab();
        let b = other.to_premul_oklab();
        let m = [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
            a[3] + (b[3] - a[3]) * t,
        ];
        Color::from_premul_oklab(m)
    }

    /// OKLab, vormultipliziert: [L·α, a·α, b·α, α] – ideal zum Interpolieren/Animieren.
    pub fn to_premul_oklab(self) -> [f32; 4] {
        let [l, a, b] = self.to_oklab();
        [l * self.a, a * self.a, b * self.a, self.a]
    }

    pub fn from_premul_oklab(v: [f32; 4]) -> Color {
        let alpha = v[3].clamp(0.0, 1.0);
        if alpha <= 1e-5 {
            return Color::TRANSPARENT;
        }
        Color::from_oklab(v[0] / alpha, v[1] / alpha, v[2] / alpha, alpha)
    }

    /// Heller/dunkler in OKLCH-Helligkeit (wahrnehmungsgleich).
    pub fn lighten(self, amount: f32) -> Color {
        let [l, c, h] = self.to_oklch();
        Color::oklcha((l + amount).clamp(0.0, 1.0), c, h, self.a)
    }

    pub fn darken(self, amount: f32) -> Color {
        self.lighten(-amount)
    }

    /// Wahrgenommene Helligkeit 0..1 (OKLab L).
    pub fn lightness(self) -> f32 {
        self.to_oklab()[0]
    }

    #[inline]
    pub fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    pub fn to_rgba8(self) -> [u8; 4] {
        let f = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        [f(self.r), f(self.g), f(self.b), f(self.a)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oklab_roundtrip() {
        let c = Color::hex(0x7c5cff);
        let [l, a, b] = c.to_oklab();
        let back = Color::from_oklab(l, a, b, 1.0);
        assert!((back.r - c.r).abs() < 1e-3 && (back.g - c.g).abs() < 1e-3 && (back.b - c.b).abs() < 1e-3);
    }

    #[test]
    fn oklch_white_black() {
        let w = Color::oklch(1.0, 0.0, 0.0);
        assert!(w.r > 0.99 && w.g > 0.99 && w.b > 0.99);
        let k = Color::oklch(0.0, 0.0, 0.0);
        assert!(k.r < 0.01);
    }

    #[test]
    fn gamut_mapping_stays_in_range() {
        let c = Color::oklch(0.7, 0.4, 145.0);
        for v in [c.r, c.g, c.b] {
            assert!((0.0..=1.0).contains(&v));
        }
    }
}
