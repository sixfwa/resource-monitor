use std::collections::VecDeque;
use std::time::{Duration, Instant};

use objc2_foundation::NSPoint;

use super::{plot_point, record_sample, rect, series_steps, Sample, SeriesStep};

fn reading(at: Instant, cpu: Option<f64>, memory: Option<f64>) -> Sample {
    Sample { at, cpu, memory }
}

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

#[test]
fn breaks_both_traces_across_a_stalled_refresh() {
    let start = Instant::now();
    let at = |seconds| start + Duration::from_secs(seconds);
    let samples: VecDeque<_> = [0, 1, 11, 12]
        .into_iter()
        .map(|seconds| reading(at(seconds), Some(25.0), Some(50.0)))
        .collect();

    assert_eq!(
        series_steps(&samples, |sample| sample.cpu),
        [
            SeriesStep::Move(at(0), 25.0),
            SeriesStep::Line(at(1), 25.0),
            SeriesStep::Move(at(11), 25.0),
            SeriesStep::Line(at(12), 25.0),
        ]
    );
    assert_eq!(
        series_steps(&samples, |sample| sample.memory),
        [
            SeriesStep::Move(at(0), 50.0),
            SeriesStep::Line(at(1), 50.0),
            SeriesStep::Move(at(11), 50.0),
            SeriesStep::Line(at(12), 50.0),
        ]
    );
}

#[test]
fn connects_one_second_readings_into_a_single_segment() {
    let start = Instant::now();
    let at = |seconds| start + Duration::from_secs(seconds);
    let samples: VecDeque<_> = [0, 1, 2, 3]
        .into_iter()
        .map(|seconds| reading(at(seconds), Some(25.0), Some(50.0)))
        .collect();

    assert_eq!(
        series_steps(&samples, |sample| sample.cpu),
        [
            SeriesStep::Move(at(0), 25.0),
            SeriesStep::Line(at(1), 25.0),
            SeriesStep::Line(at(2), 25.0),
            SeriesStep::Line(at(3), 25.0),
        ]
    );
    assert_eq!(
        series_steps(&samples, |sample| sample.memory),
        [
            SeriesStep::Move(at(0), 50.0),
            SeriesStep::Line(at(1), 50.0),
            SeriesStep::Line(at(2), 50.0),
            SeriesStep::Line(at(3), 50.0),
        ]
    );
}

#[test]
fn connects_at_three_seconds_and_breaks_just_above() {
    let start = Instant::now();
    let boundary = start + Duration::from_secs(3);
    let just_above = boundary + Duration::from_millis(3001);
    let samples = VecDeque::from([
        reading(start, Some(25.0), Some(50.0)),
        reading(boundary, Some(30.0), Some(55.0)),
        reading(just_above, Some(35.0), Some(60.0)),
    ]);

    assert_eq!(
        series_steps(&samples, |sample| sample.cpu),
        [
            SeriesStep::Move(start, 25.0),
            SeriesStep::Line(boundary, 30.0),
            SeriesStep::Move(just_above, 35.0),
        ]
    );
    assert_eq!(
        series_steps(&samples, |sample| sample.memory),
        [
            SeriesStep::Move(start, 50.0),
            SeriesStep::Line(boundary, 55.0),
            SeriesStep::Move(just_above, 60.0),
        ]
    );
}

#[test]
fn breaks_each_series_independently_at_its_own_missing_values() {
    let start = Instant::now();
    let at = |seconds| start + Duration::from_secs(seconds);
    let samples = VecDeque::from([
        reading(at(0), Some(10.0), Some(50.0)),
        reading(at(1), None, Some(51.0)),
        reading(at(2), Some(12.0), Some(52.0)),
        reading(at(3), Some(13.0), None),
        reading(at(4), Some(14.0), Some(54.0)),
        reading(at(5), None, Some(55.0)),
    ]);

    assert_eq!(
        series_steps(&samples, |sample| sample.cpu),
        [
            SeriesStep::Move(at(0), 10.0),
            SeriesStep::Missing,
            SeriesStep::Move(at(2), 12.0),
            SeriesStep::Line(at(3), 13.0),
            SeriesStep::Line(at(4), 14.0),
            SeriesStep::Missing,
        ]
    );
    assert_eq!(
        series_steps(&samples, |sample| sample.memory),
        [
            SeriesStep::Move(at(0), 50.0),
            SeriesStep::Line(at(1), 51.0),
            SeriesStep::Line(at(2), 52.0),
            SeriesStep::Missing,
            SeriesStep::Move(at(4), 54.0),
            SeriesStep::Line(at(5), 55.0),
        ]
    );
}
