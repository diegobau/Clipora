use clipora_core::{content_hash, Clock, Frame, IngestDecision, IngestEvent, IngestPolicy, Origin, Rect};
use std::{cell::Cell, rc::Rc, time::Duration};

#[derive(Clone, Default)]
struct FakeClock(Rc<Cell<Duration>>);
impl Clock for FakeClock { fn now(&self) -> Duration { self.0.get() } }
impl FakeClock { fn advance(&self, ms: u64) { self.0.set(self.0.get() + Duration::from_millis(ms)); } }
fn event(hash: [u8; 32], sequence: u32) -> IngestEvent { IngestEvent { hash, origin: Origin::External, sequence } }
fn frame(width: u32, height: u32) -> Frame { Frame { bounds: Rect { x: 0, y: 0, width, height }, rgba: vec![0; 8] } }

#[test]
fn sha256_abc_known_vector() {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(b"abc");
    assert_eq!(digest.as_slice(), &[
        0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea,
        0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22, 0x23,
        0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c,
        0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00, 0x15, 0xad,
    ]);
}

#[test]
fn hashes_include_dimensions_and_are_stable() {
    let a = content_hash(&frame(1, 2));
    assert_ne!(a, content_hash(&frame(2, 1)));
    assert_eq!(a, [209,157,136,129,129,82,6,218,236,251,91,184,138,141,38,231,164,37,8,160,76,232,5,109,72,250,114,79,176,85,249,75]);
}
#[test]
fn self_write_is_once_and_later_copy_processes() {
    let clock = FakeClock::default(); let mut policy = IngestPolicy::new(clock.clone(), Duration::from_secs(3), Duration::from_millis(750), 4);
    let h = [1;32]; policy.register_self_write(h);
    assert_eq!(policy.decide(event(h, 1)), IngestDecision::SuppressSelfWrite);
    clock.advance(751);
    assert_eq!(policy.decide(event(h, 2)), IngestDecision::Process);
}
#[test]
fn burst_by_hash_or_sequence_and_recopy() {
    let clock = FakeClock::default(); let mut p = IngestPolicy::new(clock.clone(), Duration::from_secs(3), Duration::from_millis(750), 4);
    assert_eq!(p.decide(event([1;32], 1)), IngestDecision::Process);
    assert_eq!(p.decide(event([1;32], 2)), IngestDecision::SuppressBurstDuplicate);
    assert_eq!(p.decide(event([2;32], 1)), IngestDecision::SuppressBurstDuplicate);
    clock.advance(751);
    assert_eq!(p.decide(event([1;32], 3)), IngestDecision::Process);
}
#[test]
fn registrations_expire_and_are_bounded() {
    let clock = FakeClock::default(); let mut p = IngestPolicy::new(clock.clone(), Duration::from_secs(3), Duration::from_millis(750), 2);
    p.register_self_write([1;32]); p.register_self_write([2;32]); p.register_self_write([3;32]);
    assert_eq!(p.decide(event([1;32], 1)), IngestDecision::Process);
    assert_eq!(p.decide(event([2;32], 2)), IngestDecision::SuppressSelfWrite);
    clock.advance(3001);
    assert_eq!(p.decide(event([3;32], 3)), IngestDecision::Process);
}
