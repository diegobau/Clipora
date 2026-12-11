#![cfg(windows)]

use clipora_platform::ClipboardMonitor;
use std::{sync::{mpsc, Mutex}, time::Duration};

// These tests share the Windows clipboard, so their writes must not overlap.
static CLIPBOARD_TEST: Mutex<()> = Mutex::new(());

fn write_image(value: u8) {
    let mut clipboard = arboard::Clipboard::new().unwrap();
    let pixels: Vec<u8> = (0..12).flat_map(|_| [value, 42, 73, 255]).collect();
    for attempt in 0..10 {
        let image = arboard::ImageData { width: 4, height: 3, bytes: pixels.clone().into() };
        if clipboard.set_image(image).is_ok() { return; }
        if attempt < 9 { std::thread::sleep(Duration::from_millis(50)); }
    }
    panic!("clipboard remained locked");
}

#[test]
fn receives_one_image() {
    let _guard = CLIPBOARD_TEST.lock().unwrap();
    let (tx, rx) = mpsc::channel();
    let _monitor = ClipboardMonitor::start(move |event| { tx.send(event).unwrap(); }).unwrap();
    write_image(31);
    let event = rx.recv_timeout(Duration::from_secs(3)).unwrap();
    assert_eq!((event.frame.bounds.width, event.frame.bounds.height), (4, 3));
    assert!(event.frame.rgba.chunks_exact(4).all(|p| p == [31, 42, 73, 255]));
    assert!(rx.recv_timeout(Duration::from_millis(500)).is_err());
}

#[test]
fn pause_and_resume() {
    let _guard = CLIPBOARD_TEST.lock().unwrap();
    let (tx, rx) = mpsc::channel();
    let monitor = ClipboardMonitor::start(move |event| { tx.send(event).unwrap(); }).unwrap();
    monitor.pause();
    assert!(monitor.is_paused());
    write_image(32);
    assert!(rx.recv_timeout(Duration::from_millis(700)).is_err());
    monitor.resume();
    assert!(!monitor.is_paused());
    write_image(33);
    let event = rx.recv_timeout(Duration::from_secs(3)).unwrap();
    assert!(event.frame.rgba.chunks_exact(4).all(|p| p == [33, 42, 73, 255]));
}

#[test]
fn repeated_start_stop_does_not_hang() {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for _ in 0..20 { ClipboardMonitor::start(|_| {}).unwrap().stop(); }
        tx.send(()).unwrap();
    });
    rx.recv_timeout(Duration::from_secs(10)).expect("start/stop hung");
}
