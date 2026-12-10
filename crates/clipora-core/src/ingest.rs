use crate::Frame;
use sha2::{Digest, Sha256};
use std::{collections::VecDeque, time::{Duration, Instant}};

pub type ContentHash = [u8; 32];

/// SHA-256 of width and height as big-endian u32, followed by packed RGBA bytes.
/// Call `validate_ingest_frame` before hashing untrusted frames.
pub fn content_hash(frame: &Frame) -> ContentHash {
    let mut hash = Sha256::new();
    hash.update(frame.bounds.width.to_be_bytes());
    hash.update(frame.bounds.height.to_be_bytes());
    hash.update(&frame.rgba);
    hash.finalize().into()
}

/// Monotonic elapsed time from an arbitrary fixed origin.
pub trait Clock { fn now(&self) -> Duration; }
pub struct SystemClock(Instant);
impl Default for SystemClock { fn default() -> Self { Self(Instant::now()) } }
impl Clock for SystemClock { fn now(&self) -> Duration { self.0.elapsed() } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin { Own, External }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IngestEvent { pub hash: ContentHash, pub origin: Origin, pub sequence: u32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IngestDecision { Process, SuppressSelfWrite, SuppressBurstDuplicate }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IgnoreReason { InvalidFrame, PrivacyExcluded, SelfWrite, BurstDuplicate, Paused, ConsentMissing }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IngestOutcome { Created, Reused, Ignored(IgnoreReason) }

/// Oldest entries are evicted at capacity. A zero capacity disables tracking.
pub struct IngestPolicy<C: Clock> {
    clock: C, ttl: Duration, burst: Duration, capacity: usize,
    writes: VecDeque<(ContentHash, Duration)>,
    events: VecDeque<(ContentHash, u32, Duration)>,
}
impl<C: Clock> IngestPolicy<C> {
    pub fn new(clock: C, ttl: Duration, burst: Duration, capacity: usize) -> Self {
        Self { clock, ttl, burst, capacity, writes: VecDeque::new(), events: VecDeque::new() }
    }
    pub fn register_self_write(&mut self, hash: ContentHash) {
        let now = self.clock.now();
        self.writes.retain(|(_, time)| now.saturating_sub(*time) <= self.ttl);
        if self.capacity == 0 { return; }
        if self.writes.len() == self.capacity { self.writes.pop_front(); }
        self.writes.push_back((hash, now));
    }
    pub fn decide(&mut self, event: IngestEvent) -> IngestDecision {
        let now = self.clock.now();
        self.writes.retain(|(_, time)| now.saturating_sub(*time) <= self.ttl);
        self.events.retain(|(_, _, time)| now.saturating_sub(*time) <= self.burst);
        if event.origin == Origin::External {
            if let Some(index) = self.writes.iter().position(|(hash, _)| *hash == event.hash) {
                self.writes.remove(index);
                return IngestDecision::SuppressSelfWrite;
            }
        }
        let duplicate = self.events.iter().any(|(hash, sequence, _)| *hash == event.hash || *sequence == event.sequence);
        if self.capacity > 0 {
            if self.events.len() == self.capacity { self.events.pop_front(); }
            self.events.push_back((event.hash, event.sequence, now));
        }
        if duplicate { IngestDecision::SuppressBurstDuplicate } else { IngestDecision::Process }
    }
}
impl Default for IngestPolicy<SystemClock> {
    fn default() -> Self { Self::new(SystemClock::default(), Duration::from_secs(3), Duration::from_millis(750), 256) }
}
