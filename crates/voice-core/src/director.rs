//! What to say and when: robot events in, phrase requests out.
//!
//! The director never blocks and never fails loudly: a disabled voice, a voice already saying
//! something more important, or a mood still in its cooldown all simply give `None`. The robot
//! calls it from its control loop and ignores the answer if it has no speaker.

use crate::generator::generate;
use crate::mood::Mood;
use crate::phrase::Phrase;
use crate::rng::{Rng, hash32};
use crate::telemetry::Telemetry;

/// Things that happen to a robot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Firmware started.
    Boot,
    /// Going down (power switch, sleep).
    Shutdown,
    /// A controller (phone, pilot app, BLE) connected.
    Connected,
    /// The controller went away.
    Disconnected,
    /// Motors enabled, ready to move.
    Armed,
    /// Motors released.
    Disarmed,
    /// A command was accepted.
    CommandOk,
    /// A command was refused (unsafe, out of range).
    CommandRefused,
    /// The IMU says the robot fell over.
    Fall,
    /// Something is close ahead (set `distance_mm` in the telemetry).
    Obstacle,
    /// The battery crossed its low threshold.
    LowBattery,
    /// Busy computing (mapping, planning, calibrating).
    Thinking,
    /// Something good happened (goal reached, a pat on the head).
    Happy,
    /// Something is wrong (fault, overcurrent, stall).
    Alarm,
    /// Something new (a sensor sees a change, a new person).
    Curious,
}

impl Event {
    /// The mood that answers an event.
    pub const fn mood(self) -> Mood {
        match self {
            Event::Boot => Mood::Boot,
            Event::Shutdown => Mood::Shutdown,
            Event::Connected => Mood::Greeting,
            Event::Disconnected | Event::CommandRefused => Mood::Negative,
            Event::Armed | Event::CommandOk => Mood::Affirmative,
            Event::Disarmed | Event::Curious => Mood::Curious,
            Event::Fall => Mood::Fall,
            Event::Obstacle => Mood::Obstacle,
            Event::LowBattery => Mood::LowBattery,
            Event::Thinking => Mood::Thinking,
            Event::Happy => Mood::Happy,
            Event::Alarm => Mood::Alarmed,
        }
    }
}

/// Minimum time between two utterances of the same mood.
pub const fn cooldown_ms(mood: Mood) -> u32 {
    match mood {
        Mood::LowBattery => 60_000,
        Mood::Fall => 3_000,
        Mood::Alarmed => 1_500,
        Mood::Obstacle => 1_200,
        Mood::Boot | Mood::Shutdown => 0,
        _ => 300,
    }
}

/// A phrase to play now.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    /// The mood.
    pub mood: Mood,
    /// The seed it was generated from (the clip path picks variant `seed % variants`).
    pub seed: u32,
    /// The phrase, already bent by the telemetry.
    pub phrase: Phrase,
}

/// Decides what the robot says.
#[derive(Clone, Debug)]
pub struct Director {
    enabled: bool,
    chatter: bool,
    counter: u32,
    salt: u32,
    rng: Rng,
    last_ms: [Option<u32>; 13],
    playing: Option<(Mood, u32)>,
    next_chatter_ms: u32,
    chatter_gap_ms: (u32, u32),
}

impl Director {
    /// A director. `salt` makes two robots chatter differently (use a chip id or a name hash).
    pub fn new(salt: u32) -> Self {
        Self {
            enabled: true,
            chatter: true,
            counter: 0,
            salt,
            rng: Rng::new(salt ^ 0x5eed),
            last_ms: [None; 13],
            playing: None,
            next_chatter_ms: 20_000,
            chatter_gap_ms: (20_000, 60_000),
        }
    }

    /// Turns the whole voice on or off at run time (the "voice present" setting).
    pub fn set_enabled(&mut self, on: bool) {
        self.enabled = on;
        if !on {
            self.playing = None;
        }
    }

    /// Whether the voice is on.
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Turns idle chatter on or off.
    pub fn set_chatter(&mut self, on: bool) {
        self.chatter = on;
    }

    /// Sets the random gap between idle chatter, in milliseconds.
    pub fn set_chatter_gap(&mut self, min_ms: u32, max_ms: u32) {
        self.chatter_gap_ms = (min_ms, max_ms.max(min_ms));
    }

    /// The mood playing at `now_ms`, if any.
    pub fn playing(&self, now_ms: u32) -> Option<Mood> {
        self.playing.filter(|(_, until)| now_ms < *until).map(|(m, _)| m)
    }

    /// The renderer finished (or was stopped) early.
    pub fn finished(&mut self) {
        self.playing = None;
    }

    /// A robot event. Returns the phrase to play, or `None` to stay quiet.
    pub fn on_event(&mut self, now_ms: u32, event: Event, telemetry: &Telemetry) -> Option<Request> {
        self.say(now_ms, event.mood(), telemetry)
    }

    /// Asks for a mood directly (console commands, demos). Same rules as [`Self::on_event`].
    pub fn say(&mut self, now_ms: u32, mood: Mood, telemetry: &Telemetry) -> Option<Request> {
        if !self.enabled {
            return None;
        }
        if let Some(last) = self.last_ms[usize::from(mood.index())]
            && now_ms.wrapping_sub(last) < cooldown_ms(mood)
        {
            return None;
        }
        if let Some(current) = self.playing(now_ms)
            && mood.priority() <= current.priority()
        {
            return None;
        }
        self.counter = self.counter.wrapping_add(1);
        let seed = hash32(self.counter ^ self.salt);
        let phrase = generate(mood, seed, telemetry);
        self.last_ms[usize::from(mood.index())] = Some(now_ms);
        self.playing = Some((mood, now_ms.wrapping_add(phrase.duration_ms())));
        Some(Request { mood, seed, phrase })
    }

    /// Call every control tick: idle chatter when nothing else is playing.
    pub fn poll(&mut self, now_ms: u32, telemetry: &Telemetry) -> Option<Request> {
        if !self.enabled || !self.chatter || self.playing(now_ms).is_some() || now_ms < self.next_chatter_ms {
            return None;
        }
        let req = self.say(now_ms, Mood::Chatter, telemetry)?;
        let (lo, hi) = self.chatter_gap_ms;
        let gap = self.rng.range(lo, hi);
        self.next_chatter_ms = now_ms
            .saturating_add(req.phrase.duration_ms())
            .saturating_add(gap);
        Some(req)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: Telemetry = Telemetry::NEUTRAL;

    #[test]
    fn disabled_voice_says_nothing() {
        let mut d = Director::new(1);
        d.set_enabled(false);
        assert!(d.on_event(0, Event::Boot, &T).is_none());
        assert!(d.poll(100_000, &T).is_none());
    }

    #[test]
    fn a_fall_interrupts_chatter_but_chatter_never_interrupts_a_fall() {
        let mut d = Director::new(1);
        assert!(d.say(0, Mood::Chatter, &T).is_some());
        assert_eq!(d.on_event(10, Event::Fall, &T).map(|r| r.mood), Some(Mood::Fall));
        assert!(d.say(20, Mood::Happy, &T).is_none());
    }

    #[test]
    fn cooldown_stops_a_flood_of_obstacle_gurgles() {
        let mut d = Director::new(1);
        let mut said = 0;
        for ms in (0..3000).step_by(50) {
            d.finished();
            said += usize::from(d.on_event(ms, Event::Obstacle, &T).is_some());
        }
        assert_eq!(said, 3); // at 0, 1200 and 2400 ms
    }

    #[test]
    fn chatter_waits_for_its_gap_and_for_silence() {
        let mut d = Director::new(7);
        d.set_chatter_gap(5_000, 5_000);
        assert!(d.poll(1_000, &T).is_none());
        let first = d.poll(20_000, &T).map(|r| r.phrase.duration_ms());
        assert!(first.is_some());
        assert!(d.poll(20_010, &T).is_none());
        let next = 20_000 + first.unwrap_or(0) + 5_000;
        assert!(d.poll(next - 1, &T).is_none());
        assert!(d.poll(next, &T).is_some());
    }

    #[test]
    fn two_robots_with_different_salts_say_different_things() {
        let a = Director::new(1)
            .say(0, Mood::Chatter, &T)
            .map(|r| r.phrase.fingerprint());
        let b = Director::new(2)
            .say(0, Mood::Chatter, &T)
            .map(|r| r.phrase.fingerprint());
        assert_ne!(a, b);
    }
}
