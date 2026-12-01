use std::collections::VecDeque;
use std::time::{Duration, Instant};

use objc2_foundation::NSPoint;

use super::{plot_point, record_sample, rect, Sample};

#[test]
fn retains_samples_at_the_sixty_second_boundary() {
    let start = Instant::now();
    let mut samples = VecDeque::new();

    for seconds in [0, 1, 30, 61] {
        record_sample(
            &mut samples,
            Sample {
                at: start + Duration::from_secs(seconds),
                cpu: Some(25.0),
                memory: Some(50.0),
            },
        );
    }

    let retained_seconds: Vec<_> = samples
        .iter()
        .map(|sample| (sample.at - start).as_secs())
        .collect();
    assert_eq!(retained_seconds, [1, 30, 61]);
}

#[test]
fn discards_all_stale_samples_after_a_long_gap() {
    let start = Instant::now();
    let after_gap = start + Duration::from_secs(120);
    let mut samples = VecDeque::new();

    for at in [start, start + Duration::from_secs(1), after_gap] {
        record_sample(
            &mut samples,
            Sample {
                at,
                cpu: Some(25.0),
                memory: Some(50.0),
            },
        );
    }

    assert_eq!(samples.len(), 1);
    assert_eq!(samples[0].at, after_gap);
}

#[test]
fn maps_sample_time_and_percentage_to_chart_coordinates() {
    let plot = rect(10.0, 20.0, 100.0, 80.0);

    assert_eq!(
        plot_point(plot, Duration::from_secs(60), 25.0),
        NSPoint::new(10.0, 40.0)
    );
    assert_eq!(
        plot_point(plot, Duration::from_secs(30), 50.0),
        NSPoint::new(60.0, 60.0)
    );
    assert_eq!(
        plot_point(plot, Duration::ZERO, 0.0),
        NSPoint::new(110.0, 20.0)
    );
    assert_eq!(
        plot_point(plot, Duration::ZERO, 100.0),
        NSPoint::new(110.0, 100.0)
    );
}
