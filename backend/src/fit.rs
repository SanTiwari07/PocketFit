//! Provisional fit policy for flat tops. All calculations use centimetres.
//! These intervals are decision aids, not standards or calibrated probabilities.

use crate::error::{ApiResult, Problem};
use serde::{Deserialize, Serialize};

const TAPE_ERROR: f64 = 0.5;
const BODY_CHEST_ERROR: f64 = 1.0;
const STRETCH_ALLOWANCE: f64 = 3.0;
const JACKET_ROOM: f64 = 4.0;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    unit: Unit,
    profile: Profile,
    garment: Garment,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Unit {
    Cm,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    kind: Kind,
    preference: Preference,
    measurements: Dimensions,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Garment {
    category: Category,
    stretch: Stretch,
    source: Source,
    measurements: Dimensions,
    #[serde(default)]
    uncertainty: Dimensions,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Dimensions {
    chest: Option<f64>,
    shoulder: Option<f64>,
    length: Option<f64>,
    sleeve: Option<f64>,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Body,
    Reference,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Category {
    Top,
    Jacket,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Preference {
    Slim,
    Regular,
    Relaxed,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Stretch {
    None,
    #[serde(rename = "stretch")]
    Elastic,
    Unknown,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Source {
    Manual,
    Scan,
    Mixed,
    Sample,
}

#[derive(Serialize)]
pub struct Fit {
    verdict: &'static str,
    confidence: &'static str,
    explanation: &'static str,
    zones: [ZoneResult; 4],
}

#[derive(Serialize, Copy, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Zone {
    Chest,
    Shoulder,
    Length,
    Sleeve,
}

#[derive(Serialize, Copy, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Status {
    Tight,
    Loose,
    Within,
    Uncertain,
    Unknown,
}

#[derive(Serialize)]
struct ZoneResult {
    zone: Zone,
    status: Status,
    actual: Option<f64>,
    baseline: Option<f64>,
    difference: Option<f64>,
    target: Option<[f64; 2]>,
    uncertainty: Option<f64>,
    explanation: String,
}

const ZONES: [Zone; 4] = [Zone::Chest, Zone::Shoulder, Zone::Length, Zone::Sleeve];

impl Dimensions {
    fn value(&self, zone: Zone) -> Option<f64> {
        match zone {
            Zone::Chest => self.chest,
            Zone::Shoulder => self.shoulder,
            Zone::Length => self.length,
            Zone::Sleeve => self.sleeve,
        }
    }

    fn valid(&self, body: bool) -> bool {
        ZONES.into_iter().all(|zone| {
            let range = match zone {
                Zone::Chest if body => 25.0..=280.0,
                Zone::Chest => 12.0..=150.0,
                Zone::Shoulder => 5.0..=120.0,
                Zone::Length => 5.0..=200.0,
                Zone::Sleeve => 1.0..=150.0,
            };
            self.value(zone).is_none_or(|x| range.contains(&x))
        })
    }
}

impl Input {
    fn target(&self, zone: Zone) -> [f64; 2] {
        use Preference::*;
        if self.profile.kind == Kind::Reference || matches!(zone, Zone::Length | Zone::Sleeve) {
            let tolerance = match zone {
                Zone::Chest | Zone::Length => 2.0,
                Zone::Shoulder | Zone::Sleeve => 1.5,
            };
            return [-tolerance, tolerance];
        }
        if zone == Zone::Shoulder {
            return match self.profile.preference {
                Slim => [-1.0, 1.0],
                Regular => [0.0, 2.0],
                Relaxed => [1.0, 5.0],
            };
        }
        let [low, high] = match self.profile.preference {
            Slim => [4.0, 8.0],
            Regular => [8.0, 14.0],
            Relaxed => [14.0, 25.0],
        };
        let layer = if matches!(self.garment.category, Category::Jacket) {
            JACKET_ROOM
        } else {
            0.0
        };
        let stretch = if self.garment.stretch == Stretch::Elastic {
            STRETCH_ALLOWANCE
        } else {
            0.0
        };
        [low + layer - stretch, high + layer]
    }

    fn compare(&self, zone: Zone) -> ZoneResult {
        use Status::*;
        let g = &self.garment;
        let circumference = self.profile.kind == Kind::Body && zone == Zone::Chest;
        let factor = if circumference { 2.0 } else { 1.0 };
        let mut info = ZoneResult {
            zone,
            status: Unknown,
            actual: g.measurements.value(zone).map(|x| factor * x),
            baseline: self.profile.measurements.value(zone),
            difference: None,
            target: None,
            uncertainty: None,
            explanation: "Add both measurements to compare this area.".into(),
        };
        let (Some(actual), Some(baseline)) = (info.actual, info.baseline) else {
            return info;
        };
        let error = g.uncertainty.value(zone);
        if error.is_none() && matches!(g.source, Source::Scan | Source::Mixed) {
            info.explanation = "This scan has no error estimate here. Check with a tape.".into();
            return info;
        }

        // Add worst-case half-widths. No assumption of independent Gaussian errors.
        let profile_error = if circumference {
            BODY_CHEST_ERROR
        } else {
            TAPE_ERROR
        };
        let margin = factor * error.unwrap_or(TAPE_ERROR).max(TAPE_ERROR) + profile_error;
        let delta = actual - baseline;
        let [low, high] = self.target(zone);
        // Discard rounding noise where an inch conversion hits an exact boundary.
        let clean = |n: f64| (n * 1e8).round() / 1e8;
        let (start, end) = (clean(delta - margin), clean(delta + margin));
        info.difference = Some(clean(delta));
        info.uncertainty = Some(clean(margin));
        info.target = Some([low, high]);
        let basis = if circumference {
            "Twice the flat chest estimates room around your body."
        } else if self.profile.kind == Kind::Reference {
            "Compared flat with your favourite garment."
        } else if zone == Zone::Shoulder {
            "Compared seam to seam with your shoulder width."
        } else {
            "Compared with your preferred garment length."
        };
        let length = matches!(zone, Zone::Length | Zone::Sleeve);
        let (status, why) = if end < low {
            if circumference && g.stretch == Stretch::Unknown && end >= low - STRETCH_ALLOWANCE {
                (Uncertain, "Fabric stretch could change this result.")
            } else if length {
                (Tight, "Likely shorter than preferred.")
            } else {
                (Tight, "Likely too snug.")
            }
        } else if start > high {
            if length {
                (Loose, "Likely longer than preferred.")
            } else {
                (Loose, "More room than preferred.")
            }
        } else if start >= low && end <= high {
            (Within, "The full estimate is within your range.")
        } else {
            (
                Uncertain,
                "The error range crosses a fit boundary. Remeasure.",
            )
        };
        info.status = status;
        info.explanation = format!("{basis} {why}");
        info
    }

    pub fn evaluate(self) -> ApiResult<Fit> {
        use Status::*;
        let Unit::Cm = self.unit;
        let g = &self.garment;
        if !self
            .profile
            .measurements
            .valid(self.profile.kind == Kind::Body)
            || !g.measurements.valid(false)
            || ZONES.iter().any(|&z| {
                g.uncertainty
                    .value(z)
                    .is_some_and(|v| !(0.0..=300.0).contains(&v))
            })
        {
            return Err(Problem::invalid());
        }
        let zones = ZONES.map(|zone| self.compare(zone));
        let any = |s| zones.iter().any(|z| z.status == s);
        let compared = zones.iter().filter(|z| z.status != Unknown).count();
        let chest = zones[0].status;
        let strong = self.profile.kind == Kind::Reference
            && g.source == Source::Manual
            && g.stretch != Stretch::Unknown
            && compared >= 2
            && zones.iter().all(|z| z.uncertainty.is_none_or(|v| v <= 1.5));
        let (verdict, explanation) = if chest == Unknown {
            (
                "uncertain",
                "Check the flat chest and your profile measurement first.",
            )
        } else if any(Uncertain) {
            (
                "uncertain",
                "A fit boundary is too close to call. Recheck the highlighted areas.",
            )
        } else if any(Tight) && any(Loose) {
            (
                "skip",
                "Different areas need opposite changes. Consider a different cut.",
            )
        } else if chest == Tight {
            (
                "larger",
                "Look for more chest room. Measure the next option before deciding.",
            )
        } else if chest == Loose {
            (
                "smaller",
                "A narrower chest may suit you better. Compare another option.",
            )
        } else if any(Tight) || any(Loose) {
            (
                "skip",
                "The chest looks suitable, but another area differs. Try another cut.",
            )
        } else if compared == 1 {
            (
                "suitable",
                "The chest is within range. Other areas still need measurements.",
            )
        } else {
            (
                "suitable",
                "The areas we could compare are within your preferred range.",
            )
        };
        let confidence = if verdict == "uncertain" {
            "low"
        } else if strong {
            "high"
        } else {
            "medium"
        };
        Ok(Fit {
            verdict,
            confidence,
            explanation,
            zones,
        })
    }
}

#[cfg(test)]
mod tests;
