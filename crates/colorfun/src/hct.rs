//! colorfun - HCT
//! ==============
//!
//! Material's description of colors, which keeps the contrast between two tones the same for all
//! hues. Ported from `@material/material-color-utilities`, see `NOTICE.md`.

use super::*;

/// The hue in degrees and the chroma of CAM16, and as tone the L* of CIELAB, from 0 for black to 100 for
/// white.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hct {
    pub hue: f64,
    pub chroma: f64,
    pub tone: f64,
}

impl Hct {
    // CAM16 with the white of sRGB, a mid-gray background and an average surround.
    const WHITE_RESPONSE: f64 = 29.980_997_194_447_333;
    const BACKGROUND_INDUCTION: f64 = 1.016_919_180_445_875_5;
    const LIGHTNESS_EXPONENT: f64 = 1.317_327_002_253_719_8;
    const CHROMA_FACTOR: f64 = 0.883_452_567_040_859_2;

    /// Chooses the tone closest to 50 that shows the chroma, or else the one that nearly does.
    pub fn key_color(hue: f64, chroma: f64) -> Self {
        let show = |tone: f64| Self::from(Color::from(Self { hue, chroma, tone }));
        let mut best = show(50.0);
        for distance in 1..50 {
            if (best.chroma.round() - chroma.round()).abs() < 0.5 {
                break;
            }
            for tone in [50.0 + f64::from(distance), 50.0 - f64::from(distance)] {
                let shown = show(tone);
                if (shown.chroma - chroma).abs() < (best.chroma - chroma).abs() {
                    best = shown;
                }
            }
        }
        Self {
            hue,
            chroma,
            tone: best.tone,
        }
    }

    fn tone_of(luminance: f64) -> f64 {
        let root = if luminance > 216.0 / 24389.0 {
            pow(luminance, 1.0 / 3.0)
        } else {
            (24389.0 / 27.0 * luminance + 16.0) / 116.0
        };
        116.0 * root - 16.0
    }

    fn luminance(self) -> f64 {
        let root = (self.tone + 16.0) / 116.0;
        let cube = root * root * root;
        if cube > 216.0 / 24389.0 {
            cube
        } else {
            (116.0 * root - 16.0) / (24389.0 / 27.0)
        }
    }

    /// Some hues look more colorful than others.
    fn hue_factor(hue_in_radians: f64) -> f64 {
        0.25 * (cos(hue_in_radians + 2.0) + 3.8) * (50000.0 / 13.0) * Self::BACKGROUND_INDUCTION
    }

    /// The color with exactly this hue, chroma and tone, if sRGB has one.
    fn solve(self) -> Option<LinearRgb> {
        let luminance = self.luminance();
        let hue = self.hue.to_radians();
        let (hue_sin, hue_cos) = (sin(hue), cos(hue));
        let hue_factor = Self::hue_factor(hue);

        let mut lightness = luminance.sqrt() * 1.1;
        for round in 1..=5 {
            let colorfulness = pow(
                self.chroma / lightness.sqrt() / Self::CHROMA_FACTOR,
                1.0 / 0.9,
            );
            let gray = Self::WHITE_RESPONSE * pow(lightness, 1.0 / Self::LIGHTNESS_EXPONENT)
                / Self::BACKGROUND_INDUCTION;
            let distance_from_gray = 23.0 * (gray + 0.305) * colorfulness
                / (23.0 * hue_factor
                    + 11.0 * colorfulness * hue_cos
                    + 108.0 * colorfulness * hue_sin);
            let redness = distance_from_gray * hue_cos;
            let yellowness = distance_from_gray * hue_sin;
            let color = LinearRgb::from_cone_responses([
                (460.0 * gray + 451.0 * redness + 288.0 * yellowness) / 1403.0,
                (460.0 * gray - 891.0 * redness - 261.0 * yellowness) / 1403.0,
                (460.0 * gray - 220.0 * redness - 6300.0 * yellowness) / 1403.0,
            ]);

            let reached = color.luminance();
            if reached <= 0.0 || color.0.iter().any(|&light| light < 0.0) {
                return None;
            }
            if round == 5 || (reached - luminance).abs() < 0.000_02 {
                let is_displayable = color.0.iter().all(|&light| light <= 1.0001);
                return is_displayable.then_some(color);
            }
            // Newton's method, with 2 * reached / lightness in place of the slope.
            lightness -= (reached - luminance) * lightness / (2.0 * reached);
        }
        None
    }

    /// The most colorful sRGB color with this hue and tone, on the surface of the sRGB cube.
    #[expect(clippy::while_float, reason = "steps are whole numbers")]
    fn solve_on_surface(self) -> Option<LinearRgb> {
        let hue = self.hue.to_radians();
        let angle = |from: f64, to: f64| (to - from).rem_euclid(TAU);

        // Starts with the closest corners on both sides of the hue.
        let corners =
            || LinearRgb::on_cube_edges(self.luminance()).map(|corner| (corner, corner.hue()));
        let (mut left, mut left_hue) =
            corners().min_by(|(_, a), (_, b)| angle(*a, hue).total_cmp(&angle(*b, hue)))?;
        let (mut right, _) =
            corners().min_by(|(_, a), (_, b)| angle(hue, *a).total_cmp(&angle(hue, *b)))?;

        // Then closes in until both ends lie between the same two of the 256 steps of each channel.
        let axes: [fn(LinearRgb) -> f64; 3] = [
            |LinearRgb([red, _, _])| red,
            |LinearRgb([_, green, _])| green,
            |LinearRgb([_, _, blue])| blue,
        ];
        for axis in axes {
            let step = |end| LinearRgb::to_channel(axis(end)) - 0.5;
            let (mut left_step, mut right_step) = if axis(left) < axis(right) {
                (step(left).floor(), step(right).ceil())
            } else {
                (step(left).ceil(), step(right).floor())
            };
            while (left_step - right_step).abs() > 1.0 {
                let middle_step = f64::midpoint(left_step, right_step).floor();
                let light = LinearRgb::from_channel(middle_step + 0.5);
                let middle = left.mix(right, (light - axis(left)) / (axis(right) - axis(left)));
                let middle_hue = middle.hue();
                if angle(left_hue, hue) < angle(left_hue, middle_hue) {
                    (right, right_step) = (middle, middle_step);
                } else {
                    (left, left_hue, left_step) = (middle, middle_hue, middle_step);
                }
            }
        }
        Some(left.mix(right, 0.5))
    }
}

impl From<Color> for Hct {
    fn from(color: Color) -> Self {
        let light = LinearRgb::from(color);
        let responses = light.cone_responses();
        let [long, medium, short] = responses;
        let (redness, yellowness) = LinearRgb::redness_and_yellowness(responses);
        let hue = atan2(yellowness, redness);

        let gray = (40.0 * long + 20.0 * medium + short) / 20.0;
        let lightness = pow(
            gray * Self::BACKGROUND_INDUCTION / Self::WHITE_RESPONSE,
            Self::LIGHTNESS_EXPONENT,
        );
        let colorfulness = Self::hue_factor(hue)
            * (redness * redness + yellowness * yellowness).sqrt()
            / ((20.0 * long + 20.0 * medium + 21.0 * short) / 20.0 + 0.305);
        Self {
            hue: hue.to_degrees().rem_euclid(360.0),
            chroma: pow(colorfulness, 0.9) * Self::CHROMA_FACTOR * lightness.sqrt(),
            tone: Self::tone_of(light.luminance()),
        }
    }
}

/// Keeps the hue and tone, and lowers the chroma to what sRGB can show.
impl From<Hct> for Color {
    fn from(target: Hct) -> Self {
        let gray = LinearRgb([target.luminance(); 3]);
        let is_gray = target.chroma < 0.0001 || !(0.0001..=99.9999).contains(&target.tone);
        let light = if is_gray {
            gray
        } else {
            target
                .solve()
                .or_else(|| target.solve_on_surface())
                .unwrap_or(gray)
        };
        light.into()
    }
}

impl LinearRgb {
    /// The points with this luminance on the twelve edges of the sRGB cube.
    fn on_cube_edges(luminance: f64) -> impl Iterator<Item = Self> {
        let [red_share, green_share, blue_share] = Self::LUMINANCE;
        [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
            .into_iter()
            .flat_map(move |(a, b)| {
                [
                    Self([
                        (luminance - a * green_share - b * blue_share) / red_share,
                        a,
                        b,
                    ]),
                    Self([
                        a,
                        (luminance - a * red_share - b * blue_share) / green_share,
                        b,
                    ]),
                    Self([
                        a,
                        b,
                        (luminance - a * red_share - b * green_share) / blue_share,
                    ]),
                ]
            })
            .filter(|point| point.0.iter().all(|light| (0.0..=1.0).contains(light)))
    }

    fn mix(self, other: Self, share: f64) -> Self {
        let [red, green, blue] = self.0;
        let [other_red, other_green, other_blue] = other.0;
        Self([
            red + (other_red - red) * share,
            green + (other_green - green) * share,
            blue + (other_blue - blue) * share,
        ])
    }

    /// How strongly the long, medium and short cones of the eye react.
    fn cone_responses(self) -> [f64; 3] {
        let [red, green, blue] = self.0;
        [
            0.120_083_356_878_450_4 * red
                + 0.238_969_449_217_088_9 * green
                + 0.027_957_428_858_611_24 * blue,
            0.058_910_866_513_759_99 * red
                + 0.297_855_025_734_387_6 * green
                + 0.032_706_661_040_083_98 * blue,
            0.010_146_692_491_640_572 * red
                + 0.053_642_143_591_866_94 * green
                + 0.329_794_017_707_120_76 * blue,
        ]
        .map(|signal| {
            let signal = pow(signal, 0.42);
            400.0 * signal / (signal + 27.13)
        })
    }

    fn from_cone_responses(responses: [f64; 3]) -> Self {
        let [long, medium, short] = responses.map(|response| {
            let signal = 27.13 * response.abs() / (400.0 - response.abs());
            response.signum() * pow(signal.max(0.0), 1.0 / 0.42)
        });
        Self([
            13.732_198_709_594_23 * long
                - 11.004_251_190_754_821 * medium
                - 0.072_786_810_891_012_13 * short,
            -2.718_159_690_779_03 * long + 5.596_580_465_940_733 * medium
                - 0.324_604_748_279_119_4 * short,
            0.019_622_899_599_665_666 * long - 0.571_738_145_388_44 * medium
                + 3.087_233_197_812_385 * short,
        ])
    }

    /// The two axes of CAM16 that make up the hue: green to red and blue to yellow.
    fn redness_and_yellowness([long, medium, short]: [f64; 3]) -> (f64, f64) {
        (
            (11.0 * long - 12.0 * medium + short) / 11.0,
            (long + medium - 2.0 * short) / 9.0,
        )
    }

    /// The CAM16 hue in radians.
    fn hue(self) -> f64 {
        let (redness, yellowness) = Self::redness_and_yellowness(self.cone_responses());
        atan2(yellowness, redness)
    }
}
