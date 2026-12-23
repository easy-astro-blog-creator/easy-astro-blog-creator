//! colorfun - Color spaces
//! =======================
//!
//! The conversions are ported from chroma.js, see `NOTICE.md`.

use super::*;

/// Lightness from 0 to 1, chroma, and a hue in degrees, which grays do not have.
///
/// Displayed as `68.273% 0.13579 243.46`, the form that `oklch(var(--name) / 0.5)` needs. The
/// numbers are rounded, but reading them back gives the same `#rrggbb` color.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklch {
    pub lightness: f64,
    pub chroma: f64,
    pub hue: Option<f64>,
}

impl fmt::Display for Oklch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lightness = (self.lightness * 1e5).round() / 1e3;
        let chroma = (self.chroma * 1e5).round() / 1e5;
        let hue = (self.hue.unwrap_or(0.0) * 1e2).round() / 1e2;
        write!(f, "{lightness}% {chroma} {hue}")
    }
}

/// The same space as [`Oklch`], with an axis from green to red and one from blue to yellow.
#[derive(Debug, Clone, Copy)]
pub struct Oklab {
    pub lightness: f64,
    pub a: f64,
    pub b: f64,
}

impl Oklab {
    pub fn chroma(self) -> f64 {
        (self.a * self.a + self.b * self.b).sqrt()
    }

    /// The distance says how different two colors look.
    pub fn distance_squared(self, other: Self) -> f64 {
        let lightness = self.lightness - other.lightness;
        let a = self.a - other.a;
        let b = self.b - other.b;
        lightness * lightness + a * a + b * b
    }
}

impl From<Color> for Oklab {
    fn from(color: Color) -> Self {
        let LinearRgb([red, green, blue]) = color.into();
        let long = cbrt(0.412_221_470_8 * red + 0.536_332_536_3 * green + 0.051_445_992_9 * blue);
        let medium = cbrt(0.211_903_498_2 * red + 0.680_699_545_1 * green + 0.107_396_956_6 * blue);
        let short = cbrt(0.088_302_461_9 * red + 0.281_718_837_6 * green + 0.629_978_700_5 * blue);
        Self {
            lightness: 0.210_454_255_3 * long + 0.793_617_785 * medium - 0.004_072_046_8 * short,
            a: 1.977_998_495_1 * long - 2.428_592_205 * medium + 0.450_593_709_9 * short,
            b: 0.025_904_037_1 * long + 0.782_771_766_2 * medium - 0.808_675_766 * short,
        }
    }
}

/// The light that the red, green and blue dots of a screen send out, from 0 to 1.
#[derive(Debug, Clone, Copy)]
pub struct LinearRgb(pub [f64; 3]);

impl LinearRgb {
    /// The shares of red, green and blue in the brightness that people see.
    pub const LUMINANCE: [f64; 3] = [0.2126, 0.7152, 0.0722];

    pub fn luminance(self) -> f64 {
        let [red, green, blue] = self.0;
        let [red_share, green_share, blue_share] = Self::LUMINANCE;
        red_share * red + green_share * green + blue_share * blue
    }

    /// Whether sRGB can show this light without clipping it, apart from rounding errors.
    pub fn is_displayable(self) -> bool {
        self.0
            .iter()
            .all(|light| (-1e-6..=1.0 + 1e-6).contains(light))
    }

    /// The light of an sRGB channel, which goes from 0 to 255.
    pub fn from_channel(channel: f64) -> f64 {
        let channel = channel / 255.0;
        if channel < 0.04045 {
            channel / 12.92
        } else {
            pow((channel + 0.055) / 1.055, 2.4)
        }
    }

    pub fn to_channel(light: f64) -> f64 {
        if light > 0.003_130_8 {
            (1.055 * pow(light, 1.0 / 2.4) - 0.055) * 255.0
        } else {
            light * 12.92 * 255.0
        }
    }
}

impl From<Oklab> for LinearRgb {
    fn from(Oklab { lightness, a, b }: Oklab) -> Self {
        let cube = |value: f64| value * value * value;
        let long = cube(lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b);
        let medium = cube(lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b);
        let short = cube(lightness - 0.089_484_177_5 * a - 1.291_485_548 * b);
        Self([
            4.076_741_662_1 * long - 3.307_711_591_3 * medium + 0.230_969_929_2 * short,
            -1.268_438_004_6 * long + 2.609_757_401_1 * medium - 0.341_319_396_5 * short,
            -0.004_196_086_3 * long - 0.703_418_614_7 * medium + 1.707_614_701 * short,
        ])
    }
}

impl From<Color> for LinearRgb {
    fn from(color: Color) -> Self {
        Self(color.0.map(|channel| Self::from_channel(channel.into())))
    }
}

impl Color {
    #[must_use]
    pub fn from_oklch(color: Oklch) -> Self {
        let hue = color.hue.unwrap_or(0.0).to_radians();
        let oklab = Oklab {
            lightness: color.lightness,
            a: cos(hue) * color.chroma,
            b: sin(hue) * color.chroma,
        };
        LinearRgb::from(oklab).into()
    }

    #[must_use]
    pub fn to_oklch(self) -> Oklch {
        let oklab = Oklab::from(self);
        let Oklab { lightness, a, b } = oklab;
        let chroma = oklab.chroma();
        let is_gray = (chroma * 1e4).round() == 0.0;
        Oklch {
            lightness,
            chroma,
            hue: (!is_gray).then(|| atan2(b, a).to_degrees().rem_euclid(360.0)),
        }
    }
}

/// Clips the channels of colors that sRGB cannot show, like chroma.js does.
impl From<LinearRgb> for Color {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clips numbers below 0 and above 255"
    )]
    fn from(light: LinearRgb) -> Self {
        Self(
            light
                .0
                .map(|light| LinearRgb::to_channel(light).round() as u8),
        )
    }
}
