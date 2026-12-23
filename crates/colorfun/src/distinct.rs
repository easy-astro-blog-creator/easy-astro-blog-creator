//! colorfun - Distinct colors
//! ==========================
//!
//! Random colors that are easy to tell apart. The next one is far from all colors before it. People also
//! tell colors apart by name, so a second green has to wait until the other families of hues have a color
//! too.

use super::*;

/// Strong colors that stand out on a white page and on a black one. None comes twice.
#[derive(Debug, Clone)]
pub struct DistinctColors {
    candidates: Vec<Candidate>,
    /// The position of the first color, until there is another color to compare with.
    first: Option<usize>,
    /// How full each family is.
    crowds: [f64; Family::ALL.len()],
}

impl DistinctColors {
    /// The number from 0 to 1 decides on the first color.
    #[must_use]
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        reason = "there are fewer than 10,000 candidates"
    )]
    pub fn new(random: f64) -> Self {
        let candidates = Candidate::all();
        Self {
            first: Some((random * candidates.len() as f64) as usize),
            candidates,
            crowds: [0.0; Family::ALL.len()],
        }
    }

    /// Makes the next colors different from this one too, as if it had been picked before.
    pub fn avoid(&mut self, color: Color) {
        let oklab = Oklab::from(color);
        self.first = None;
        // Grays belong to no family.
        let colorfulness = (oklab.chroma() / 0.04).min(1.0);
        for ((crowd, share), family) in self
            .crowds
            .iter_mut()
            .zip(Family::shares(color))
            .zip(Family::ALL)
        {
            *crowd += colorfulness * share * family.weight;
        }
        for candidate in &mut self.candidates {
            candidate.nearest = candidate
                .nearest
                .min(candidate.oklab.distance_squared(oklab));
        }
    }

    fn best(&self) -> Option<usize> {
        self.candidates
            .iter()
            .map(|candidate| candidate.score(&self.crowds))
            .enumerate()
            .filter(|(_, score)| *score > 0.0)
            // The first one wins a tie.
            .reduce(|best, next| if next.1 > best.1 { next } else { best })
            .map(|(index, _)| index)
    }
}

impl Iterator for DistinctColors {
    type Item = Color;

    fn next(&mut self) -> Option<Color> {
        let index = self.first.or_else(|| self.best())?;
        let color = self.candidates.get(index)?.color;
        self.avoid(color);
        Some(color)
    }
}

/// A color that can be picked, and what decides when.
#[derive(Debug, Clone, Copy)]
struct Candidate {
    color: Color,
    oklab: Oklab,
    families: [f64; Family::ALL.len()],
    /// 1 for the strongest colors of a hue. Dull colors are a little less welcome.
    appeal: f64,
    /// The squared distance to the most similar color that was picked.
    nearest: f64,
}

impl Candidate {
    const LIGHTNESS: RangeInclusive<f64> = 0.5..=0.85;
    const CHROMA: RangeInclusive<f64> = 0.1..=0.23;
    const SECTORS: usize = 36;

    /// An even grid through OKLAB.
    fn all() -> Vec<Self> {
        let step = |step: i32| f64::from(step) / 50.0;
        let grid = (0..=50).flat_map(move |lightness| {
            (-20..=20).flat_map(move |a| {
                (-20..=20).map(move |b| Oklab {
                    lightness: step(lightness),
                    a: step(a),
                    b: step(b),
                })
            })
        });
        let mut known = HashSet::new();
        let mut candidates: Vec<Self> = grid
            .map(LinearRgb::from)
            .filter(|light| light.is_displayable())
            .map(Color::from)
            .map(|color| (color, Oklab::from(color)))
            .filter(|(_, oklab)| {
                Self::LIGHTNESS.contains(&oklab.lightness) && Self::CHROMA.contains(&oklab.chroma())
            })
            .filter(|&(color, _)| known.insert(color))
            .map(|(color, oklab)| Self {
                color,
                oklab,
                families: Family::shares(color),
                appeal: 1.0,
                nearest: f64::INFINITY,
            })
            .collect();
        Self::rate(&mut candidates);
        candidates
    }

    /// Sets the appeal from the chroma, compared with the strongest color of similar hues.
    #[expect(
        clippy::arithmetic_side_effects,
        clippy::indexing_slicing,
        reason = "sectors are always below 36"
    )]
    fn rate(candidates: &mut [Self]) {
        let mut strongest = [0.0_f64; Self::SECTORS];
        for candidate in &*candidates {
            let (sector, _) = candidate.sector();
            strongest[sector] = strongest[sector].max(candidate.oklab.chroma());
        }
        let next = |sector: usize| (sector + 1) % Self::SECTORS;
        let widened: [f64; Self::SECTORS] = array::from_fn(|sector| {
            let previous = (sector + Self::SECTORS - 1) % Self::SECTORS;
            strongest[previous]
                .max(strongest[sector])
                .max(strongest[next(sector)])
        });
        for candidate in candidates {
            let (sector, offset) = candidate.sector();
            let limit = widened[sector] * (1.0 - offset) + widened[next(sector)] * offset;
            candidate.appeal = 0.75 + 0.25 * (candidate.oklab.chroma() / limit).min(1.0);
        }
    }

    /// The part of the color wheel with the hue, and how far into it the hue is, from 0 to 1.
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the number is from 0 to 36"
    )]
    fn sector(&self) -> (usize, f64) {
        let turn = (atan2(self.oklab.b, self.oklab.a) / TAU).rem_euclid(1.0);
        let position = turn * 36.0;
        (position as usize % Self::SECTORS, position.fract())
    }

    /// The best next color is far from all others and belongs to a family that is still empty.
    fn score(&self, crowds: &[f64; Family::ALL.len()]) -> f64 {
        let crowd: f64 = self
            .families
            .iter()
            .zip(crowds)
            .map(|(share, crowd)| share * crowd)
            .sum();
        self.nearest * self.appeal * self.appeal / pow(1.0 + crowd, 16.0)
    }
}

/// Hues that people call by the same name. A color between two families belongs to both.
struct Family {
    /// The middle of the family on the HSL color wheel, in degrees.
    hue: f64,
    /// How much one color fills the family.
    weight: f64,
}

impl Family {
    /// Red, orange, yellow, green, teal, blue, violet and pink.
    const ALL: [Self; 8] = [
        Self::new(0.0, 1.0),
        Self::new(30.0, 1.0),
        Self::new(60.0, 1.0),
        Self::new(120.0, 1.0),
        Self::new(180.0, 2.0),
        Self::new(240.0, 1.0),
        Self::new(275.0, 2.0),
        Self::new(320.0, 4.0),
    ];

    const fn new(hue: f64, weight: f64) -> Self {
        Self { hue, weight }
    }

    /// How much of the color belongs to each family, 1 in total.
    fn shares(color: Color) -> [f64; Self::ALL.len()] {
        let hue = Self::hue(color);
        let closeness =
            Self::ALL.map(|family| exp(8.0 * (cos((hue - family.hue).to_radians()) - 1.0)));
        let total: f64 = closeness.iter().sum();
        closeness.map(|closeness| closeness / total)
    }

    fn hue(Color(channels): Color) -> f64 {
        let [red, green, blue] = channels.map(|channel| f64::from(channel) / 255.0);
        let high = red.max(green).max(blue);
        let range = high - red.min(green).min(blue);
        let sixths = if range == 0.0 {
            0.0
        } else if red >= high {
            (green - blue) / range
        } else if green >= high {
            2.0 + (blue - red) / range
        } else {
            4.0 + (red - green) / range
        };
        (sixths * 60.0).rem_euclid(360.0)
    }
}
