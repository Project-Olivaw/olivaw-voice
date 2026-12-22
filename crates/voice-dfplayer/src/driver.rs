//! Spaces commands so the module keeps up, and tracks whether it is playing.
//!
//! The module ignores commands sent too close together and needs time after power-up before it
//! reads the card. The driver holds at most a few pending commands, sends them one per
//! `GAP_MS`, and lets a new play request replace a pending one. It never waits: the firmware
//! calls [`Driver::poll`] from any periodic task and writes the bytes it returns.

use crate::bank;
use crate::frame::{Command, FRAME, Reply};
use voice_core::Mood;

/// Minimum time between two commands (`[measure]` on the clone; 30 ms is common practice).
pub const GAP_MS: u32 = 40;
/// Time after power-up before the first command (`[measure]`: clones take 0.5 to 2 s).
pub const BOOT_MS: u32 = 1500;
const QUEUE: usize = 4;

/// The command scheduler.
#[derive(Clone, Debug)]
pub struct Driver {
    queue: [Option<Command>; QUEUE],
    ready_at_ms: u32,
    busy_pin: bool,
    online: bool,
    /// Errors the module reported since start.
    pub errors: u32,
}

impl Driver {
    /// A driver for a module powered at `now_ms`, starting at `volume` (0 to 30).
    pub fn new(now_ms: u32, volume: u8) -> Self {
        let mut d = Self {
            queue: [None; QUEUE],
            ready_at_ms: now_ms + BOOT_MS,
            busy_pin: false,
            online: false,
            errors: 0,
        };
        d.push(Command::SelectCard);
        d.push(Command::Volume(volume));
        d
    }

    fn push(&mut self, c: Command) {
        if let Some(slot) = self.queue.iter_mut().find(|s| s.is_none()) {
            *slot = Some(c);
        } else {
            self.queue[QUEUE - 1] = Some(c);
        }
    }

    /// Plays the clip for a mood; replaces a play request that has not been sent yet.
    pub fn play(&mut self, mood: Mood, seed: u32) {
        let (folder, track) = bank::locate(mood, seed);
        let c = Command::PlayFolder { folder, track };
        if let Some(slot) = self
            .queue
            .iter_mut()
            .find(|s| matches!(s, Some(Command::PlayFolder { .. })))
        {
            *slot = Some(c);
        } else {
            self.push(c);
        }
    }

    /// Sets the volume (0 to 30).
    pub fn set_volume(&mut self, volume: u8) {
        self.push(Command::Volume(volume));
    }

    /// Stops playback now (queued plays are dropped).
    pub fn stop(&mut self) {
        for s in &mut self.queue {
            if matches!(s, Some(Command::PlayFolder { .. })) {
                *s = None;
            }
        }
        self.push(Command::Stop);
    }

    /// The BUSY pin level: it is low while the module plays. Pass `true` when it reads low.
    pub fn set_busy(&mut self, playing: bool) {
        self.busy_pin = playing;
    }

    /// Whether the module is playing (by its BUSY pin).
    pub fn is_playing(&self) -> bool {
        self.busy_pin
    }

    /// Whether the module has announced itself (0x3F). Unwired modules never do.
    pub fn online(&self) -> bool {
        self.online
    }

    /// Hands a reply from the parser to the driver.
    pub fn on_reply(&mut self, r: Reply) {
        match r {
            Reply::Online(_) => self.online = true,
            Reply::Error(_) => self.errors += 1,
            _ => {}
        }
    }

    /// The next frame to write, if one is due at `now_ms`.
    pub fn poll(&mut self, now_ms: u32) -> Option<[u8; FRAME]> {
        if (now_ms.wrapping_sub(self.ready_at_ms) as i32) < 0 {
            return None;
        }
        let c = self.queue[0]?;
        self.queue.rotate_left(1);
        self.queue[QUEUE - 1] = None;
        self.ready_at_ms = now_ms + GAP_MS;
        Some(c.encode(false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cmd(f: [u8; FRAME]) -> u8 {
        f[3]
    }

    #[test]
    fn waits_for_boot_then_sets_up_the_card_and_volume() {
        let mut d = Driver::new(0, 20);
        assert!(d.poll(100).is_none());
        assert_eq!(d.poll(BOOT_MS).map(cmd), Some(0x09));
        assert!(d.poll(BOOT_MS + 10).is_none(), "gap between commands");
        let v = d.poll(BOOT_MS + GAP_MS);
        assert_eq!(v.map(cmd), Some(0x06));
        assert_eq!(v.map(|f| f[6]), Some(20));
    }

    #[test]
    fn a_new_play_replaces_one_still_waiting() {
        let mut d = Driver::new(0, 20);
        d.play(Mood::Happy, 0);
        d.play(Mood::Fall, 0);
        let frames: Vec<_> = (0..10).filter_map(|i| d.poll(BOOT_MS + i * GAP_MS)).collect();
        let plays: Vec<_> = frames.iter().filter(|f| f[3] == 0x0f).collect();
        assert_eq!(plays.len(), 1);
        assert_eq!(plays[0][5], bank::folder(Mood::Fall));
    }

    #[test]
    fn stop_cancels_a_pending_play() {
        let mut d = Driver::new(0, 20);
        d.play(Mood::Happy, 0);
        d.stop();
        let frames: Vec<_> = (0..10).filter_map(|i| d.poll(BOOT_MS + i * GAP_MS)).collect();
        assert!(frames.iter().all(|f| f[3] != 0x0f));
        assert!(frames.iter().any(|f| f[3] == 0x16));
    }

    #[test]
    fn an_unwired_module_stays_offline_and_nothing_blocks() {
        let mut d = Driver::new(0, 20);
        for t in 0..100 {
            let _ = d.poll(t * 50);
        }
        assert!(!d.online() && !d.is_playing());
    }
}
