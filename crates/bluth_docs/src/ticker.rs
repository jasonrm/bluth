use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::response::IntoResponse;
use bluth::datastar::{AsyncSse, PatchElements, PatchMode, SseSink, Target};
use bluth::{Element, Route};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/ticker")]
pub struct TickerUrl;

pub const TICKER_TEXT: Target<FlipboardFrame> = Target::new("ticker-text");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Element)]
pub enum Flap {
    #[el(
        span,
        class = "inline-flex items-center justify-center w-7 h-10 rounded bg-gray-950 border border-gray-800 text-green-400"
    )]
    Locked(char),
    #[el(
        span,
        class = "inline-flex items-center justify-center w-7 h-10 rounded bg-gray-950 border border-gray-800 text-gray-400"
    )]
    Flipping(char),
    #[el(span, class = "inline-block w-3")]
    Space(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq, Element)]
#[el(div, class = "flex flex-wrap items-center gap-0.5")]
pub struct FlipboardFrame {
    #[el]
    pub flaps: Vec<Flap>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DrumSlot {
    target: char,
    start: usize,
    distance: usize,
}

impl DrumSlot {
    fn at(seed: u64, slot: usize, target: char) -> Self {
        let mixed = splitmix64(seed ^ (slot as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let len = Flipboard::GLYPHS.len();
        match Flipboard::GLYPHS.iter().position(|&b| b as char == target) {
            Some(target_index) => {
                let distance = 1 + (mixed as usize) % (len - 1);
                let start = (target_index + len - distance) % len;
                Self {
                    target,
                    start,
                    distance,
                }
            }
            None => {
                let distance = 1 + (mixed as usize) % len;
                let start = ((mixed >> 32) as usize) % len;
                Self {
                    target,
                    start,
                    distance,
                }
            }
        }
    }

    fn flap(&self, step: usize) -> Flap {
        if step >= self.distance {
            Flap::Locked(self.target)
        } else {
            let index = (self.start + step) % Flipboard::GLYPHS.len();
            Flap::Flipping(Flipboard::GLYPHS[index] as char)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flipboard {
    pub message: &'static str,
    pub seed: u64,
}

impl Flipboard {
    const GLYPHS: &'static [u8] =
        b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789,.-!?";

    pub const fn new(message: &'static str, seed: u64) -> Self {
        Self { message, seed }
    }

    pub fn frames(self) -> FlipboardFrames {
        let max_distance = self
            .message
            .chars()
            .enumerate()
            .filter(|&(_, ch)| ch != ' ')
            .map(|(slot, target)| DrumSlot::at(self.seed, slot, target).distance)
            .max()
            .unwrap_or(0);
        FlipboardFrames {
            board: self,
            step: 0,
            total: max_distance + 1,
        }
    }

    pub fn frame(&self, step: usize) -> FlipboardFrame {
        let flaps = self
            .message
            .chars()
            .enumerate()
            .map(|(slot, target)| {
                if target == ' ' {
                    Flap::Space(" ")
                } else {
                    DrumSlot::at(self.seed, slot, target).flap(step)
                }
            })
            .collect();
        FlipboardFrame { flaps }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlipboardFrames {
    pub board: Flipboard,
    step: usize,
    total: usize,
}

impl Iterator for FlipboardFrames {
    type Item = FlipboardFrame;

    fn next(&mut self) -> Option<Self::Item> {
        if self.step < self.total {
            let frame = self.board.frame(self.step);
            self.step += 1;
            Some(frame)
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.total.saturating_sub(self.step);
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for FlipboardFrames {}

const fn splitmix64(mut state: u64) -> u64 {
    state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    state = (state ^ (state >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    state = (state ^ (state >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    state ^ (state >> 31)
}

pub struct Ticker;

impl Ticker {
    pub const MESSAGE: &'static str = "Hello World from Bluth";
    pub const FRAME_INTERVAL: Duration = Duration::from_millis(40);

    pub async fn stream() -> impl IntoResponse {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos() as u64)
            .unwrap_or(0);
        Self::sse(Flipboard::new(Self::MESSAGE, seed), Self::FRAME_INTERVAL)
    }

    pub fn sse(board: Flipboard, interval: Duration) -> impl IntoResponse {
        AsyncSse::new(async move |sink: SseSink| {
            for (index, frame) in board.frames().enumerate() {
                if index > 0 && !interval.is_zero() {
                    tokio::time::sleep(interval).await;
                }
                sink.send(PatchElements {
                    mode: PatchMode::Inner,
                    ..PatchElements::at(TICKER_TEXT, frame)
                })
                .await?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    use bluth::testing::SseTranscript;

    #[test]
    fn flipboard_advances_each_slot_around_drum_until_target() {
        let board = Flipboard::new(Ticker::MESSAGE, 42);
        let frames: Vec<FlipboardFrame> = board.frames().collect();
        let len = Flipboard::GLYPHS.len();

        assert!(frames.len() >= 2 && frames.len() <= len);

        let first = &frames[0];
        assert_eq!(first.flaps.len(), Ticker::MESSAGE.len());
        for (flap, target) in first.flaps.iter().zip(Ticker::MESSAGE.chars()) {
            if target == ' ' {
                assert_eq!(*flap, Flap::Space(" "));
            } else {
                match *flap {
                    Flap::Flipping(ch) => assert_ne!(ch, target),
                    other => panic!("expected flipping flap on frame 0, got {other:?}"),
                }
            }
        }

        // Every flipping slot advances one step forward around the drum per frame,
        // and once locked, never flips again.
        for pair in frames.windows(2) {
            for (prev, next) in pair[0].flaps.iter().zip(&pair[1].flaps) {
                match (*prev, *next) {
                    (Flap::Space(" "), Flap::Space(" ")) => {}
                    (Flap::Locked(a), Flap::Locked(b)) => assert_eq!(a, b),
                    (Flap::Flipping(a), Flap::Flipping(b) | Flap::Locked(b)) => {
                        let a_idx = Flipboard::GLYPHS
                            .iter()
                            .position(|&g| g as char == a)
                            .expect("glyph on drum");
                        let expected = Flipboard::GLYPHS[(a_idx + 1) % len] as char;
                        assert_eq!(b, expected);
                    }
                    other => panic!("unexpected flap transition: {other:?}"),
                }
            }
        }

        // Each slot resolves on the exact frame equal to its forward drum distance
        // from its starting glyph to its target glyph, regardless of position.
        let mut settle_frames = Vec::new();
        for (slot, target) in Ticker::MESSAGE.chars().enumerate() {
            if target == ' ' {
                continue;
            }
            let start = match first.flaps[slot] {
                Flap::Flipping(ch) => ch,
                other => panic!("expected flipping flap at slot {slot}, got {other:?}"),
            };
            let start_idx = Flipboard::GLYPHS
                .iter()
                .position(|&g| g as char == start)
                .expect("start on drum");
            let target_idx = Flipboard::GLYPHS
                .iter()
                .position(|&g| g as char == target)
                .expect("target on drum");
            let expected_step = (target_idx + len - start_idx) % len;
            let actual_step = frames
                .iter()
                .position(|frame| frame.flaps[slot] == Flap::Locked(target))
                .expect("slot settles");
            assert_eq!(actual_step, expected_step);
            settle_frames.push(actual_step);
        }

        // Slots resolve out of order (not strictly left-to-right).
        assert!(settle_frames.windows(2).any(|pair| pair[1] < pair[0]));

        // Penultimate frame still has at least one flipping flap; final frame is fully settled.
        let penultimate = &frames[frames.len() - 2];
        assert!(
            penultimate
                .flaps
                .iter()
                .any(|flap| matches!(flap, Flap::Flipping(_)))
        );

        let last = frames.last().expect("final frame");
        let last_text: String = last
            .flaps
            .iter()
            .map(|flap| match flap {
                Flap::Locked(ch) | Flap::Flipping(ch) => *ch,
                Flap::Space(_) => ' ',
            })
            .collect();
        assert_eq!(last_text, Ticker::MESSAGE);
        assert!(
            last.flaps
                .iter()
                .all(|flap| !matches!(flap, Flap::Flipping(_)))
        );
    }

    #[test]
    fn flipboard_handles_empty_and_spaces_only_messages() {
        let empty: Vec<FlipboardFrame> = Flipboard::new("", 1).frames().collect();
        assert_eq!(empty.len(), 1);
        assert!(empty[0].flaps.is_empty());

        let spaces: Vec<FlipboardFrame> = Flipboard::new("   ", 1).frames().collect();
        assert_eq!(spaces.len(), 1);
        assert_eq!(
            spaces[0].flaps,
            vec![Flap::Space(" "), Flap::Space(" "), Flap::Space(" ")]
        );
    }

    #[tokio::test]
    async fn sse_streams_flipboard_patches_ending_with_message() {
        let board = Flipboard::new(Ticker::MESSAGE, 7);
        let expected_frames = board.frames().len();
        let response = Ticker::sse(board, Duration::ZERO).into_response();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let raw = String::from_utf8(bytes.to_vec()).expect("utf8");
        let transcript: SseTranscript = raw.parse().expect("parse sse");
        let patches = transcript.patches();

        assert_eq!(patches.len(), expected_frames);
        for patch in &patches {
            assert_eq!(patch.selector.as_deref(), Some("#ticker-text"));
            assert_eq!(patch.mode, PatchMode::Inner);
        }
        assert!(patches[0].elements.contains("text-gray-400"));
        assert!(!patches[0].elements.contains("text-green-400"));

        let final_patch = patches.last().expect("final patch");
        assert!(!final_patch.elements.contains("text-gray-400"));
        assert_eq!(
            final_patch.elements,
            board.frame(expected_frames - 1).to_string()
        );
    }
}
