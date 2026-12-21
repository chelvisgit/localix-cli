use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn at(secs: u64, nanos: u32) -> SystemTime {
    UNIX_EPOCH + Duration::new(secs, nanos)
}

#[test]
fn a_whole_second_carries_no_fraction() {
    assert_eq!(
        super::timestamp(at(1_704_067_200, 0)).as_deref(),
        Some("2024-01-01T00:00:00Z")
    );
    assert_eq!(
        super::timestamp(at(0, 0)).as_deref(),
        Some("1970-01-01T00:00:00Z")
    );
}

#[test]
fn the_clock_follows_the_second() {
    assert_eq!(
        super::timestamp(at(1_704_070_861, 0)).as_deref(),
        Some("2024-01-01T01:01:01Z")
    );
}

#[test]
fn the_fraction_drops_only_trailing_zeroes() {
    assert_eq!(
        super::timestamp(at(1_704_067_200, 520_000_000)).as_deref(),
        Some("2024-01-01T00:00:00.52Z")
    );
    assert_eq!(
        super::timestamp(at(1_704_067_200, 100_000_000)).as_deref(),
        Some("2024-01-01T00:00:00.1Z")
    );
    assert_eq!(
        super::timestamp(at(1_704_067_200, 1)).as_deref(),
        Some("2024-01-01T00:00:00.000000001Z")
    );
    assert_eq!(
        super::timestamp(at(1_704_067_200, 999_999_999)).as_deref(),
        Some("2024-01-01T00:00:00.999999999Z")
    );
}
