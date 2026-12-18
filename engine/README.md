# lockedin-engine

The portable part of LockedIn: block lifecycle and saved state, with the system behind interfaces
that can be faked. So far it holds the countdown arithmetic (ported from
`Sources/LockedInCore/Countdown.swift`) and a seeded random number generator for tests.

It builds and tests offline as a normal user, using the standard library only. The Swift app and
daemon do not use it.

```sh
cd engine
cargo test --offline
```

## Countdown and the Swift one

The port differs in one way: the anchor never moves back. In Swift, if a clock reading earlier than
the anchor is recorded (by `reanchor`, a save or a restart), the time between the two is subtracted
again once the clock is right, and the block ends early. `Countdown::resume` replaces
`resumedRemaining` and returns a countdown that is already anchored safely.

## Rust version

The oldest supported version is **Rust 1.75**, the compiler Ubuntu 24.04 ships (`apt install cargo`).
It is set as `rust-version` in `Cargo.toml`, and CI tests with it and with stable.

## Dependencies

None. `Cargo.lock` is committed, and `tests/lockfile.rs` fails if it lists a package that is not
this project's own. A new crate of ours goes in its `OWN_PACKAGES` list.

## Random numbers

`Rng` is SplitMix64. A seed gives the same numbers on every platform, so a failing run can be
replayed. It is **not for security use**.
