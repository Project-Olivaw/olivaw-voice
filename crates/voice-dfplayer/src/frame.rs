//! The serial frame: `7E FF 06 CMD FB PH PL CH CL EF`.
//!
//! Version 0xFF, length 6, a command byte, a feedback flag (1 asks the module for an ACK), a
//! 16-bit parameter, a 16-bit checksum (the two's complement of the sum of the six bytes after
//! the start byte) and the end byte. 9600 baud, 8 data bits, no parity, 1 stop bit.

/// Start byte.
pub const START: u8 = 0x7e;
/// Version byte.
pub const VERSION: u8 = 0xff;
/// Length byte (version to parameter).
pub const LEN: u8 = 0x06;
/// End byte.
pub const END: u8 = 0xef;
/// Bytes per frame.
pub const FRAME: usize = 10;
/// Highest volume the module accepts.
pub const VOLUME_MAX: u8 = 30;

/// Commands this kit uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Play `track` (1 to 255) in `folder` (1 to 99): files `NN/TTT*.mp3`.
    PlayFolder {
        /// Folder number, `01` to `99`.
        folder: u8,
        /// Track number, `001` to `255`.
        track: u8,
    },
    /// Volume 0 to 30.
    Volume(u8),
    /// Use the microSD card as the source.
    SelectCard,
    /// Stop playback.
    Stop,
    /// Soft reset of the module.
    Reset,
    /// Ask for the current volume (answer 0x43).
    QueryVolume,
}

impl Command {
    /// Command byte and parameter.
    pub fn code(self) -> (u8, u16) {
        match self {
            Command::PlayFolder { folder, track } => (
                0x0f,
                u16::from(folder.clamp(1, 99)) << 8 | u16::from(track.max(1)),
            ),
            Command::Volume(v) => (0x06, u16::from(v.min(VOLUME_MAX))),
            Command::SelectCard => (0x09, 0x0002),
            Command::Stop => (0x16, 0),
            Command::Reset => (0x0c, 0),
            Command::QueryVolume => (0x43, 0),
        }
    }

    /// The 10 bytes to send. `ack` asks the module to confirm with a 0x41 reply.
    pub fn encode(self, ack: bool) -> [u8; FRAME] {
        let (cmd, param) = self.code();
        let [ph, pl] = param.to_be_bytes();
        let body = [VERSION, LEN, cmd, u8::from(ack), ph, pl];
        let [ch, cl] = checksum(&body).to_be_bytes();
        [
            START, body[0], body[1], body[2], body[3], body[4], body[5], ch, cl, END,
        ]
    }
}

/// Two's complement of the sum of the six body bytes.
pub fn checksum(body: &[u8; 6]) -> u16 {
    let sum: u16 = body.iter().map(|b| u16::from(*b)).sum();
    0u16.wrapping_sub(sum)
}

/// What the module says back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    /// A track on the card finished (0x3D), with its global index.
    Finished(u16),
    /// The module (re)started and lists its storage (0x3F).
    Online(u16),
    /// Error (0x40): 1 busy, 2 sleeping, 3 serial error, 4 checksum, 5 track out of range,
    /// 6 track not found, 7 insertion error, 8 card error, 10 entered sleep.
    Error(u16),
    /// Acknowledgement of a command sent with `ack` (0x41).
    Ack,
    /// Card inserted (0x3A) or removed (0x3B).
    Card(bool),
    /// Any other answer, raw.
    Other(u8, u16),
}

/// Byte-by-byte reply parser: feed it what the UART receives.
#[derive(Clone, Debug, Default)]
pub struct ReplyParser {
    buf: [u8; FRAME],
    n: usize,
    /// Frames thrown away for a bad length, end byte or checksum.
    pub rejected: u32,
}

impl ReplyParser {
    /// A parser waiting for a start byte.
    pub const fn new() -> Self {
        Self {
            buf: [0; FRAME],
            n: 0,
            rejected: 0,
        }
    }

    /// Feeds one byte; returns a reply when a whole valid frame has arrived.
    pub fn push(&mut self, b: u8) -> Option<Reply> {
        if self.n == 0 && b != START {
            return None;
        }
        self.buf[self.n] = b;
        self.n += 1;
        if self.n < FRAME {
            return None;
        }
        self.n = 0;
        let f = self.buf;
        let body = [f[1], f[2], f[3], f[4], f[5], f[6]];
        if f[1] != VERSION
            || f[2] != LEN
            || f[9] != END
            || checksum(&body) != u16::from_be_bytes([f[7], f[8]])
        {
            self.rejected += 1;
            return None;
        }
        let param = u16::from_be_bytes([f[5], f[6]]);
        Some(match f[3] {
            0x3d => Reply::Finished(param),
            0x3f => Reply::Online(param),
            0x40 => Reply::Error(param),
            0x41 => Reply::Ack,
            0x3a => Reply::Card(true),
            0x3b => Reply::Card(false),
            c => Reply::Other(c, param),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_frame_matches_the_worked_example() {
        // Volume 15: sum FF+06+06+00+00+0F = 0x011A, checksum 0x10000 - 0x11A = 0xFEE6.
        assert_eq!(
            Command::Volume(15).encode(false),
            [0x7e, 0xff, 0x06, 0x06, 0x00, 0x00, 0x0f, 0xfe, 0xe6, 0xef]
        );
    }

    #[test]
    fn folder_play_packs_folder_high_and_track_low() {
        let f = Command::PlayFolder { folder: 2, track: 7 }.encode(false);
        assert_eq!(&f[3..7], &[0x0f, 0x00, 0x02, 0x07]);
        assert_eq!(f[9], END);
    }

    #[test]
    fn out_of_range_arguments_are_clamped_not_sent() {
        assert_eq!(Command::Volume(99).code(), (0x06, 30));
        assert_eq!(Command::PlayFolder { folder: 0, track: 0 }.code(), (0x0f, 0x0101));
    }

    #[test]
    fn parser_reads_a_finished_reply_after_noise() {
        let mut p = ReplyParser::new();
        let body = [0xff, 0x06, 0x3d, 0x00, 0x00, 0x05];
        let [ch, cl] = checksum(&body).to_be_bytes();
        let frame = [0x7e, 0xff, 0x06, 0x3d, 0x00, 0x00, 0x05, ch, cl, 0xef];
        let mut got = None;
        for b in [0x00, 0x13].iter().chain(frame.iter()) {
            got = got.or(p.push(*b));
        }
        assert_eq!(got, Some(Reply::Finished(5)));
    }

    #[test]
    fn parser_rejects_a_bad_checksum() {
        let mut p = ReplyParser::new();
        let mut f = Command::Stop.encode(false);
        f[8] ^= 1;
        assert!(f.iter().all(|b| p.push(*b).is_none()));
        assert_eq!(p.rejected, 1);
    }
}
