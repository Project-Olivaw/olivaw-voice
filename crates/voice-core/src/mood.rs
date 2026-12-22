//! The moods a robot can express. Each has a recipe in `gen`; the index is stable because the
//! MP3-TF-16P card layout (one folder per mood) and the robots' event tables depend on it.

/// What the robot wants to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Mood {
    /// Pleased: quick rising chirps, bright.
    Happy = 0,
    /// A question: chirps then a long rise that hangs in the air.
    Curious = 1,
    /// "Yes, done": two bright beeps, the second higher.
    Affirmative = 2,
    /// "No" or sad: a slow falling glide with a slow wobble.
    Negative = 3,
    /// Alarm: a fast warble and a siren, loud and metallic.
    Alarmed = 4,
    /// Computing: soft blips at a steady rate.
    Thinking = 5,
    /// Hello: a rise-fall-rise contour and a chirp.
    Greeting = 6,
    /// Waking up: an accelerating arpeggio and an opening sweep.
    Boot = 7,
    /// Going to sleep: a long falling sigh, the filter closing.
    Shutdown = 8,
    /// Tired: a slow drooping two-tone.
    LowBattery = 9,
    /// Falling over: a shriek up and a long ring-modulated scream down.
    Fall = 10,
    /// Something close ahead: a low ring-modulated gurgle.
    Obstacle = 11,
    /// Idle talk: a random string of syllables that never repeats exactly.
    Chatter = 12,
}

impl Mood {
    /// Every mood, in index order.
    pub const ALL: [Mood; 13] = [
        Mood::Happy,
        Mood::Curious,
        Mood::Affirmative,
        Mood::Negative,
        Mood::Alarmed,
        Mood::Thinking,
        Mood::Greeting,
        Mood::Boot,
        Mood::Shutdown,
        Mood::LowBattery,
        Mood::Fall,
        Mood::Obstacle,
        Mood::Chatter,
    ];

    /// Stable index, 0 to 12.
    pub const fn index(self) -> u8 {
        self as u8
    }

    /// Mood from its index.
    pub fn from_index(i: u8) -> Option<Self> {
        Self::ALL.get(usize::from(i)).copied()
    }

    /// File-name slug.
    pub const fn slug(self) -> &'static str {
        match self {
            Mood::Happy => "happy",
            Mood::Curious => "curious",
            Mood::Affirmative => "affirmative",
            Mood::Negative => "negative",
            Mood::Alarmed => "alarmed",
            Mood::Thinking => "thinking",
            Mood::Greeting => "greeting",
            Mood::Boot => "boot",
            Mood::Shutdown => "shutdown",
            Mood::LowBattery => "low-battery",
            Mood::Fall => "fall",
            Mood::Obstacle => "obstacle",
            Mood::Chatter => "chatter",
        }
    }

    /// Mood from its slug.
    pub fn from_slug(s: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|m| m.slug() == s)
    }

    /// Who wins when two want the voice at once: higher interrupts lower.
    pub const fn priority(self) -> u8 {
        match self {
            Mood::Fall => 9,
            Mood::Alarmed => 8,
            Mood::Shutdown => 7,
            Mood::Boot => 6,
            Mood::Obstacle => 5,
            Mood::LowBattery => 4,
            Mood::Negative | Mood::Affirmative => 3,
            Mood::Greeting | Mood::Happy | Mood::Curious => 2,
            Mood::Thinking => 1,
            Mood::Chatter => 0,
        }
    }
}
