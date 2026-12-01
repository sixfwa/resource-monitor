use super::memory_reading;

const BYTES_PER_GIB: u64 = 1 << 30;

#[test]
fn reports_memory_percentage_and_amount_in_gib() {
    let used = BYTES_PER_GIB + BYTES_PER_GIB / 2;
    let reading = memory_reading(used, 4 * BYTES_PER_GIB).unwrap();

    assert_eq!(reading.percent, 37.5);
    assert_eq!(reading.amount, "1.5 / 4.0 GiB");
}

#[test]
fn omits_memory_reading_when_total_is_unavailable() {
    assert!(memory_reading(BYTES_PER_GIB, 0).is_none());
}

#[test]
fn caps_reported_memory_usage_at_total_capacity() {
    let reading = memory_reading(5 * BYTES_PER_GIB, 4 * BYTES_PER_GIB).unwrap();

    assert_eq!(reading.percent, 100.0);
    assert_eq!(reading.amount, "4.0 / 4.0 GiB");
}
