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
pub struct Flipboard {
    pub message: &'static str,
    pub seed: u64,
    pub lead_frames: usize,
    pub frames_per_letter: usize,
}

impl Flipboard {
    const GLYPHS: &'static [u8] =
        b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789,.-!?";
    const STRIDES: &'static [usize] = &[
        5, 7, 13, 17, 19, 23, 25, 29, 31, 35, 37, 41, 43, 47, 49, 53, 55, 59, 61,
    ];
    pub const DEFAULT_LEAD_FRAMES: usize = 6;
    pub const DEFAULT_FRAMES_PER_LETTER: usize = 2;

    pub const fn new(message: &'static str, seed: u64) -> Self {
        Self {
            message,
            seed,
            lead_frames: Self::DEFAULT_LEAD_FRAMES,
            frames_per_letter: Self::DEFAULT_FRAMES_PER_LETTER,
        }
    }

    pub fn frames(self) -> FlipboardFrames {
        let letters = self.message.chars().filter(|&ch| ch != ' ').count();
        let total = if letters == 0 {
            1
        } else {
            self.lead_frames + (letters - 1) * self.frames_per_letter.max(1) + 1
        };
        FlipboardFrames {
            board: self,
            step: 0,
            total,
        }
    }

    pub fn frame(&self, step: usize) -> FlipboardFrame {
        let cadence = self.frames_per_letter.max(1);
        let mut letter_index = 0usize;
        let flaps = self
            .message
            .chars()
            .enumerate()
            .map(|(slot, target)| {
                if target == ' ' {
                    Flap::Space(" ")
                } else {
                    let settle_step = self.lead_frames + letter_index * cadence;
                    letter_index += 1;
                    if step >= settle_step {
                        Flap::Locked(target)
                    } else {
                        Flap::Flipping(self.glyph(slot, target, step))
                    }
                }
            })
            .collect();
        FlipboardFrame { flaps }
    }

    fn glyph(&self, slot: usize, target: char, step: usize) -> char {
        let mixed = splitmix64(self.seed ^ (slot as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let stride = Self::STRIDES[((mixed >> 32) as usize) % Self::STRIDES.len()];
        let target_index = Self::GLYPHS.iter().position(|&b| b as char == target);
        match target_index {
            Some(skip) => {
                let count = Self::GLYPHS.len() - 1;
                let start = (mixed as usize) % count;
                let pos = (start + step.wrapping_mul(stride)) % count;
                let index = if pos >= skip { pos + 1 } else { pos };
                Self::GLYPHS[index] as char
            }
            None => {
                let count = Self::GLYPHS.len();
                let start = (mixed as usize) % count;
                let index = (start + step.wrapping_mul(stride)) % count;
                Self::GLYPHS[index] as char
            }
        }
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
    pub const FRAME_INTERVAL: Duration = Duration::from_millis(50);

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
    fn flipboard_scrambles_then_locks_letter_by_letter() {
        let board = Flipboard::new(Ticker::MESSAGE, 42);
        let frames: Vec<FlipboardFrame> = board.frames().collect();

        assert_eq!(frames.len(), 43);

        let first = &frames[0];
        let first_text: String = first
            .flaps
            .iter()
            .map(|flap| match flap {
                Flap::Locked(ch) | Flap::Flipping(ch) => *ch,
                Flap::Space(_) => ' ',
            })
            .collect();
        assert_eq!(first.flaps.len(), Ticker::MESSAGE.len());
        assert_ne!(first_text, Ticker::MESSAGE);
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

        for pair in frames.windows(2) {
            for (prev, next) in pair[0].flaps.iter().zip(&pair[1].flaps) {
                if let (Flap::Flipping(a), Flap::Flipping(b)) = (*prev, *next) {
                    assert_ne!(a, b);
                }
            }
        }

        let locked_counts: Vec<usize> = frames
            .iter()
            .map(|frame| {
                frame
                    .flaps
                    .iter()
                    .filter(|flap| matches!(flap, Flap::Locked(_)))
                    .count()
            })
            .collect();
        assert_eq!(locked_counts[0], 0);
        assert_eq!(locked_counts[5], 0);
        assert_eq!(locked_counts[6], 1);
        assert_eq!(locked_counts[7], 1);
        assert_eq!(locked_counts[8], 2);
        assert_eq!(*locked_counts.last().expect("final frame"), 19);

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
        let response = Ticker::sse(board, Duration::ZERO).into_response();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let raw = String::from_utf8(bytes.to_vec()).expect("utf8");
        let transcript: SseTranscript = raw.parse().expect("parse sse");
        let patches = transcript.patches();

        assert_eq!(patches.len(), 43);
        for patch in &patches {
            assert_eq!(patch.selector.as_deref(), Some("#ticker-text"));
            assert_eq!(patch.mode, PatchMode::Inner);
        }
        assert!(patches[0].elements.contains("text-gray-400"));
        assert!(!patches[0].elements.contains("text-green-400"));

        let final_patch = patches.last().expect("final patch");
        assert!(!final_patch.elements.contains("text-gray-400"));
        assert_eq!(final_patch.elements, board.frame(42).to_string());
    }
}
