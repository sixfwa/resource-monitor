use std::cell::RefCell;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::{declare_class, msg_send_id, mutability, ClassType, DeclaredClass};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityImageRole, NSBezierPath, NSColor, NSLineCapStyle,
    NSLineJoinStyle, NSView,
};
use objc2_foundation::{ns_string, MainThreadMarker, NSObjectProtocol, NSPoint, NSRect};

use super::{rect, theme};

pub(super) const HISTORY: Duration = Duration::from_secs(60);
const MAX_CONNECTED_GAP: Duration = Duration::from_secs(3);
const PADDING: f64 = 4.0;
const DOT_RADIUS: f64 = 2.5;

pub(super) struct Sample {
    at: Instant,
    cpu: Option<f64>,
    memory: Option<f64>,
}

// How one sample extends a series: start a segment, continue it, or leave a gap.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SeriesStep {
    Move(Instant, f64),
    Line(Instant, f64),
    Missing,
}

declare_class!(
    pub(super) struct UsageChart;

    // The view and its samples stay on the AppKit main thread.
    unsafe impl ClassType for UsageChart {
        type Super = NSView;
        type Mutability = mutability::MainThreadOnly;
        const NAME: &'static str = "ResourceMonitorUsageChart";
    }

    impl DeclaredClass for UsageChart {
        type Ivars = RefCell<VecDeque<Sample>>;
    }

    unsafe impl NSObjectProtocol for UsageChart {}

    unsafe impl UsageChart {
        #[method(drawRect:)]
        fn draw_rect(&self, _: NSRect) {
            let size = self.bounds().size;
            let plot = rect(PADDING, PADDING, size.width - 2.0 * PADDING, size.height - 2.0 * PADDING);
            let samples = self.ivars().borrow();
            let [cpu, memory] = theme::series_colors();

            draw_grid(plot);
            if let Some(latest) = samples.back() {
                let now = latest.at;
                draw_series(plot, &cpu, now, &samples, false, |sample| sample.cpu);
                draw_series(plot, &memory, now, &samples, true, |sample| sample.memory);
            }
        }
    }
);

impl UsageChart {
    pub(super) fn new(plot: NSRect, mtm: MainThreadMarker) -> Retained<Self> {
        let frame = rect(
            plot.origin.x - PADDING,
            plot.origin.y - PADDING,
            plot.size.width + 2.0 * PADDING,
            plot.size.height + 2.0 * PADDING,
        );
        let view = mtm.alloc::<Self>().set_ivars(RefCell::new(VecDeque::new()));
        unsafe {
            let view: Retained<Self> = msg_send_id![super(view), initWithFrame: frame];
            view.setAccessibilityElement(true);
            view.setAccessibilityRole(Some(NSAccessibilityImageRole));
            view.setAccessibilityLabel(Some(ns_string!("CPU and memory usage history")));
            view
        }
    }

    pub(super) fn push(&self, cpu: Option<f64>, memory: Option<f64>) {
        record_sample(
            &mut self.ivars().borrow_mut(),
            Sample {
                at: Instant::now(),
                cpu,
                memory,
            },
        );
        unsafe { self.setNeedsDisplay(true) };
    }
}

fn record_sample(samples: &mut VecDeque<Sample>, sample: Sample) {
    while samples
        .front()
        .is_some_and(|oldest| sample.at - oldest.at > HISTORY)
    {
        samples.pop_front();
    }
    samples.push_back(sample);
}

fn series_steps(
    samples: &VecDeque<Sample>,
    usage: impl Fn(&Sample) -> Option<f64>,
) -> Vec<SeriesStep> {
    let mut steps = Vec::with_capacity(samples.len());
    let mut previous_at: Option<Instant> = None;

    for sample in samples {
        let Some(percent) = usage(sample) else {
            previous_at = None;
            steps.push(SeriesStep::Missing);
            continue;
        };
        let at = sample.at;
        let connects = previous_at.is_some_and(|previous| at - previous <= MAX_CONNECTED_GAP);
        let step = if connects {
            SeriesStep::Line(at, percent)
        } else {
            SeriesStep::Move(at, percent)
        };
        steps.push(step);
        previous_at = Some(at);
    }
    steps
}

fn draw_grid(plot: NSRect) {
    let left = plot.origin.x;
    let bottom = plot.origin.y;
    let right = left + plot.size.width;
    let top = bottom + plot.size.height;
    // The drawRect callback provides AppKit's drawing context.
    unsafe {
        let path = NSBezierPath::bezierPath();
        path.setLineWidth(0.5);
        for y in [bottom, bottom + plot.size.height / 2.0, top] {
            path.moveToPoint(NSPoint::new(left, y));
            path.lineToPoint(NSPoint::new(right, y));
        }
        for x in [left, left + plot.size.width / 2.0, right] {
            path.moveToPoint(NSPoint::new(x, bottom));
            path.lineToPoint(NSPoint::new(x, top));
        }
        theme::grid_color().setStroke();
        path.stroke();
    }
}

fn draw_series(
    plot: NSRect,
    color: &NSColor,
    now: Instant,
    samples: &VecDeque<Sample>,
    dashed: bool,
    usage: impl Fn(&Sample) -> Option<f64>,
) {
    unsafe {
        let path = NSBezierPath::bezierPath();
        path.setLineWidth(1.75);
        path.setLineCapStyle(NSLineCapStyle::Round);
        path.setLineJoinStyle(NSLineJoinStyle::Round);
        if dashed {
            let mut pattern = [3.0, 4.0];
            path.setLineDash_count_phase(pattern.as_mut_ptr(), pattern.len() as isize, 0.0);
        }
        let mut latest = None;

        for step in series_steps(samples, usage) {
            match step {
                SeriesStep::Move(at, percent) => {
                    let point = plot_point(plot, now - at, percent);
                    path.moveToPoint(point);
                    latest = Some(point);
                }
                SeriesStep::Line(at, percent) => {
                    let point = plot_point(plot, now - at, percent);
                    path.lineToPoint(point);
                    latest = Some(point);
                }
                SeriesStep::Missing => latest = None,
            }
        }

        color.setStroke();
        path.stroke();
        if let Some(point) = latest {
            color.setFill();
            NSBezierPath::bezierPathWithOvalInRect(rect(
                point.x - DOT_RADIUS,
                point.y - DOT_RADIUS,
                2.0 * DOT_RADIUS,
                2.0 * DOT_RADIUS,
            ))
            .fill();
        }
    }
}

fn plot_point(plot: NSRect, age: Duration, percent: f64) -> NSPoint {
    let elapsed_fraction = age.as_secs_f64() / HISTORY.as_secs_f64();
    NSPoint::new(
        plot.origin.x + plot.size.width * (1.0 - elapsed_fraction),
        plot.origin.y + plot.size.height * percent / 100.0,
    )
}

#[cfg(test)]
mod tests;
