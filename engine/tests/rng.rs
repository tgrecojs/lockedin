use lockedin_engine::Rng;

fn take(seed: u64, count: usize) -> Vec<u64> {
    let mut rng = Rng::new(seed);
    (0..count).map(|_| rng.next_u64()).collect()
}

// Published SplitMix64 outputs. If these change, every recorded seed replays differently.
#[test]
fn same_seed_gives_the_same_numbers_on_every_platform() {
    assert_eq!(
        take(0, 5),
        [
            0xE220_A839_7B1D_CDAF,
            0x6E78_9E6A_A1B9_65F4,
            0x06C4_5D18_8009_454F,
            0xF88B_B8A8_724C_81EC,
            0x1B39_896A_51A8_749B,
        ]
    );
    assert_eq!(
        take(1_234_567, 5),
        [
            6_457_827_717_110_365_317,
            3_203_168_211_198_807_973,
            9_817_491_932_198_370_423,
            4_593_380_528_125_082_431,
            16_408_922_859_458_223_821,
        ]
    );
}

#[test]
fn bounded_numbers_are_pinned_too() {
    let mut rng = Rng::new(42);
    let got: Vec<u64> = (0..8).map(|_| rng.below(10)).collect();
    assert_eq!(got, [3, 1, 8, 4, 0, 2, 5, 8]);
}

#[test]
fn bounded_numbers_stay_in_range() {
    let mut rng = Rng::new(7);
    for bound in [1, 2, 3, 1000, 1 << 63, (1 << 63) + 1, u64::MAX] {
        for _ in 0..1000 {
            assert!(rng.below(bound) < bound, "seed 7, bound {}", bound);
        }
    }
}

#[test]
#[should_panic(expected = "bound above zero")]
fn a_zero_bound_is_a_bug() {
    Rng::new(0).below(0);
}
