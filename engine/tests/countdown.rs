use lockedin_engine::Countdown;

const NS: u64 = 1_000_000_000;

// The first four tests are the cases in the Swift `CountdownTests` suite.

#[test]
fn decreases_with_monotonic_time() {
    let mut c = Countdown::new(100.0, 50 * NS);
    assert_eq!(c.remaining(60 * NS), 90.0);
    c.reanchor(60 * NS);
    assert_eq!(c.anchor_remaining(), 90.0);
    c.extend(30.0, 70 * NS);
    assert_eq!(c.remaining(70 * NS), 110.0);
    assert!(c.remaining(200 * NS) < 0.0);
}

#[test]
fn resume_same_boot_subtracts_downtime() {
    let r = Countdown::resume(500.0, 100 * NS, "A", "A", 160 * NS).remaining(160 * NS);
    assert_eq!(r, 440.0);
}

#[test]
fn resume_after_reboot_keeps_saved_remaining() {
    let r = Countdown::resume(500.0, 100 * NS, "A", "B", 5 * NS).remaining(5 * NS);
    assert_eq!(r, 500.0);
}

#[test]
fn clock_going_backwards_never_extends() {
    let c = Countdown::new(100.0, 50 * NS);
    assert_eq!(c.remaining(10 * NS), 100.0);
}

// Branches of Swift's `resumedRemaining` that the Swift suite does not reach.

#[test]
fn resume_with_unknown_boot_id_keeps_saved_remaining() {
    let r = Countdown::resume(500.0, 100 * NS, "", "", 160 * NS).remaining(160 * NS);
    assert_eq!(r, 500.0);
}

#[test]
fn resume_with_clock_behind_the_save_keeps_saved_remaining() {
    let r = Countdown::resume(500.0, 100 * NS, "A", "A", 99 * NS).remaining(99 * NS);
    assert_eq!(r, 500.0);
}

// A reading earlier than the anchor must never be recorded, or the time between it and the anchor
// is subtracted a second time once the clock is right again. Swift records it.

#[test]
fn reanchor_with_an_earlier_reading_does_not_count_time_twice() {
    let mut c = Countdown::new(100.0, 50 * NS);
    c.reanchor(10 * NS);
    assert_eq!(c.anchor_monotonic_ns(), 50 * NS);
    assert_eq!(c.remaining(60 * NS), 90.0);
}

#[test]
fn extend_with_an_earlier_reading_does_not_count_time_twice() {
    let mut c = Countdown::new(100.0, 50 * NS);
    c.extend(30.0, 10 * NS);
    assert_eq!(c.remaining(60 * NS), 120.0);
}

#[test]
fn resume_with_an_earlier_reading_does_not_count_time_twice() {
    // Saved with 100 s left at 50. The first reading after the restart is 10.
    let c = Countdown::resume(100.0, 50 * NS, "A", "A", 10 * NS);
    assert_eq!(c.remaining(10 * NS), 100.0);
    assert_eq!(c.remaining(60 * NS), 90.0);
}

#[test]
fn saving_after_an_earlier_reading_does_not_count_time_twice() {
    let mut c = Countdown::new(100.0, 50 * NS);
    c.reanchor(10 * NS);
    let resumed = Countdown::resume(
        c.anchor_remaining(),
        c.anchor_monotonic_ns(),
        "A",
        "A",
        60 * NS,
    );
    assert_eq!(resumed.remaining(60 * NS), 90.0);
}
