//! What the robot is doing, in a form the voice can bend itself with. Every field has a neutral
//! value, so a robot that knows nothing (or has no such sensor) passes [`Telemetry::NEUTRAL`].

/// A snapshot of the robot's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Telemetry {
    /// Signed speed as a share of top speed, -1000 to 1000.
    pub speed_permille: i16,
    /// Body tilt from upright in hundredths of a degree (signed).
    pub tilt_cdeg: i16,
    /// Nearest obstacle ahead in millimetres. 0 means unknown or nothing seen.
    pub distance_mm: u16,
    /// Battery state of charge, 0 to 1000. 1000 when unknown.
    pub battery_permille: u16,
}

/// How a phrase is bent by the telemetry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bend {
    /// Pitch multiplier.
    pub pitch: f32,
    /// Duration multiplier (below 1 is faster).
    pub tempo: f32,
    /// Extra vibrato depth in cents (a wobbly voice when tilted).
    pub wobble_cents: u16,
    /// 0 when nothing is close, 1 when an obstacle touches the bumper.
    pub urgency: f32,
}

impl Telemetry {
    /// A robot standing still, upright, nothing ahead, battery full.
    pub const NEUTRAL: Self = Self {
        speed_permille: 0,
        tilt_cdeg: 0,
        distance_mm: 0,
        battery_permille: 1000,
    };

    /// Distance at which an obstacle starts to matter.
    pub const NEAR_MM: u16 = 1000;
    /// Battery share below which the voice sounds tired.
    pub const TIRED_PERMILLE: u16 = 300;

    /// The bend to apply when a phrase is generated.
    pub fn bend(&self) -> Bend {
        let speed = f32::from(self.speed_permille.unsigned_abs().min(1000)) / 1000.0;
        let mut pitch = 1.0 + 0.25 * speed;
        let mut tempo = 1.0 - 0.3 * speed;
        if self.battery_permille < Self::TIRED_PERMILLE {
            let tired =
                f32::from(Self::TIRED_PERMILLE - self.battery_permille) / f32::from(Self::TIRED_PERMILLE);
            pitch *= 1.0 - 0.2 * tired;
            tempo *= 1.0 + 0.4 * tired;
        }
        let tilt_deg = f32::from(self.tilt_cdeg.unsigned_abs()) / 100.0;
        let wobble_cents = (tilt_deg.min(30.0) * 2.0) as u16;
        let urgency = if self.distance_mm == 0 || self.distance_mm >= Self::NEAR_MM {
            0.0
        } else {
            f32::from(Self::NEAR_MM - self.distance_mm) / f32::from(Self::NEAR_MM)
        };
        Bend {
            pitch,
            tempo,
            wobble_cents,
            urgency,
        }
    }

    /// Live pitch multiplier in permille for a phrase already playing: pitch follows the wheels.
    pub fn live_pitch_permille(&self) -> u16 {
        let speed = u32::from(self.speed_permille.unsigned_abs().min(1000));
        (1000 + speed / 4) as u16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_bends_nothing() {
        let b = Telemetry::NEUTRAL.bend();
        assert!((b.pitch - 1.0).abs() < 1e-6 && (b.tempo - 1.0).abs() < 1e-6);
        assert_eq!(b.wobble_cents, 0);
        assert!(b.urgency.abs() < 1e-6);
        assert_eq!(Telemetry::NEUTRAL.live_pitch_permille(), 1000);
    }

    #[test]
    fn full_speed_is_higher_and_faster_and_reverse_counts_too() {
        let t = Telemetry {
            speed_permille: -1000,
            ..Telemetry::NEUTRAL
        };
        let b = t.bend();
        assert!((b.pitch - 1.25).abs() < 1e-6);
        assert!((b.tempo - 0.7).abs() < 1e-6);
        assert_eq!(t.live_pitch_permille(), 1250);
    }

    #[test]
    fn empty_battery_is_lower_and_slower() {
        let b = Telemetry {
            battery_permille: 0,
            ..Telemetry::NEUTRAL
        }
        .bend();
        assert!((b.pitch - 0.8).abs() < 1e-6);
        assert!((b.tempo - 1.4).abs() < 1e-6);
    }

    #[test]
    fn urgency_grows_as_the_obstacle_comes_closer() {
        let far = Telemetry {
            distance_mm: 900,
            ..Telemetry::NEUTRAL
        }
        .bend()
        .urgency;
        let near = Telemetry {
            distance_mm: 100,
            ..Telemetry::NEUTRAL
        }
        .bend()
        .urgency;
        assert!(near > far && (near - 0.9).abs() < 1e-6);
        assert!(
            Telemetry {
                distance_mm: 4000,
                ..Telemetry::NEUTRAL
            }
            .bend()
            .urgency
            .abs()
                < 1e-6
        );
    }
}
