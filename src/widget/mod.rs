mod chart;
mod theme;

use chart::{UsageChart, HISTORY};
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameDarkAqua, NSBackingStoreType, NSBox,
    NSBoxType, NSColor, NSFloatingWindowLevel, NSScreen, NSTextAlignment, NSTextField,
    NSTitlebarSeparatorStyle, NSView, NSWindow, NSWindowButton, NSWindowStyleMask,
    NSWindowTitleVisibility,
};
use objc2_foundation::{ns_string, MainThreadMarker, NSPoint, NSRect, NSSize, NSString};

use crate::metrics::Reading;

const WIDTH: f64 = 320.0;
const HEIGHT: f64 = 216.0;
const INSET: f64 = 18.0;

pub(super) struct Widget {
    window: Retained<NSWindow>,
    cpu_percent: Retained<NSTextField>,
    memory_percent: Retained<NSTextField>,
    memory_detail: Retained<NSTextField>,
    chart: Retained<UsageChart>,
}

impl Widget {
    pub(super) fn new(mtm: MainThreadMarker) -> Self {
        let window = make_window(mtm);
        let content = window.contentView().expect("window has a content view");
        add_header(&content, mtm);

        let [cpu_color, memory_color] = theme::series_colors();
        let cpu_percent = add_readout(&content, ns_string!("CPU"), INSET, &cpu_color, mtm);
        let memory_percent = add_readout(&content, ns_string!("MEMORY"), 140.0, &memory_color, mtm);
        let memory_detail = add_label(
            &content,
            ns_string!("—"),
            rect(184.0, 156.0, WIDTH - INSET - 184.0, 16.0),
            mtm,
        );
        unsafe {
            memory_detail.setFont(Some(&theme::mono_font(10.0)));
            memory_detail.setTextColor(Some(&theme::muted_text()));
            memory_detail.setAlignment(NSTextAlignment::Right);
        }

        Self {
            window,
            cpu_percent,
            memory_percent,
            memory_detail,
            chart: add_chart(&content, mtm),
        }
    }

    pub(super) fn show(&self) {
        self.window.makeKeyAndOrderFront(None);
    }

    pub(super) fn update(&self, reading: &Reading) {
        let memory_percent = if let Some(memory) = &reading.memory {
            unsafe {
                self.memory_detail
                    .setStringValue(&NSString::from_str(&memory.amount));
            }
            Some(memory.percent)
        } else {
            None
        };

        set_percent(&self.cpu_percent, reading.cpu_percent);
        set_percent(&self.memory_percent, memory_percent);
        self.chart.push(reading.cpu_percent, memory_percent);
    }
}

fn make_window(mtm: MainThreadMarker) -> Retained<NSWindow> {
    let window = unsafe {
        let window = NSWindow::initWithContentRect_styleMask_backing_defer(
            mtm.alloc(),
            rect(0.0, 0.0, WIDTH, HEIGHT),
            NSWindowStyleMask::Titled | NSWindowStyleMask::FullSizeContentView,
            NSBackingStoreType::NSBackingStoreBuffered,
            false,
        );
        window.setReleasedWhenClosed(false);
        window.setAppearance(NSAppearance::appearanceNamed(NSAppearanceNameDarkAqua).as_deref());
        window.setTitlebarSeparatorStyle(NSTitlebarSeparatorStyle::None);
        window.setOpaque(false);
        window.setBackgroundColor(Some(&theme::window_background()));
        window
    };
    window.setTitle(ns_string!("Resource Monitor"));
    window.setTitleVisibility(NSWindowTitleVisibility::NSWindowTitleHidden);
    window.setTitlebarAppearsTransparent(true);
    for control in [
        NSWindowButton::NSWindowCloseButton,
        NSWindowButton::NSWindowMiniaturizeButton,
        NSWindowButton::NSWindowZoomButton,
    ] {
        if let Some(button) = window.standardWindowButton(control) {
            button.setHidden(true);
        }
    }
    window.setLevel(NSFloatingWindowLevel);
    window.setMovableByWindowBackground(true);

    if let Some(screen) = NSScreen::mainScreen(mtm) {
        let frame = screen.visibleFrame();
        window.setFrameTopLeftPoint(NSPoint::new(
            frame.origin.x + frame.size.width - WIDTH - 20.0,
            frame.origin.y + frame.size.height - 20.0,
        ));
    } else {
        window.center();
    }

    window
}

fn add_header(content: &NSView, mtm: MainThreadMarker) {
    let title = add_label(
        content,
        ns_string!("Resource Monitor"),
        rect(INSET, HEIGHT - 28.0, WIDTH - 2.0 * INSET, 18.0),
        mtm,
    );
    unsafe {
        title.setFont(Some(&theme::title_font()));
        title.setTextColor(Some(&theme::title_text()));
        title.setAlignment(NSTextAlignment::Center);

        let separator =
            NSBox::initWithFrame(mtm.alloc(), rect(INSET, 177.0, WIDTH - 2.0 * INSET, 1.0));
        separator.setBoxType(NSBoxType::NSBoxSeparator);
        content.addSubview(&separator);
    }
}

fn add_chart(content: &NSView, mtm: MainThreadMarker) -> Retained<UsageChart> {
    let left = 51.0;
    let right = WIDTH - INSET;
    let bottom = 32.0;
    let height = 87.0;
    let chart = UsageChart::new(rect(left, bottom, right - left, height), mtm);
    unsafe { content.addSubview(&chart) };

    for (text, y) in [
        (ns_string!("0%"), bottom),
        (ns_string!("50%"), bottom + height / 2.0),
        (ns_string!("100%"), bottom + height),
    ] {
        let tick = axis_label(content, text, rect(INSET - 4.0, y - 8.0, 33.0, 16.0), mtm);
        unsafe { tick.setAlignment(NSTextAlignment::Right) };
    }

    let start = NSString::from_str(&format!("{}s ago", HISTORY.as_secs()));
    axis_label(content, &start, rect(left - 2.0, 9.0, 60.0, 16.0), mtm);
    let now = axis_label(
        content,
        ns_string!("Now"),
        rect(right - 33.0, 9.0, 35.0, 16.0),
        mtm,
    );
    unsafe { now.setAlignment(NSTextAlignment::Right) };
    chart
}

fn axis_label(
    content: &NSView,
    value: &NSString,
    frame: NSRect,
    mtm: MainThreadMarker,
) -> Retained<NSTextField> {
    let text = add_label(content, value, frame, mtm);
    unsafe {
        text.setFont(Some(&theme::mono_font(10.0)));
        text.setTextColor(Some(&theme::muted_text()));
    }
    text
}

fn add_readout(
    content: &NSView,
    name: &NSString,
    x: f64,
    color: &NSColor,
    mtm: MainThreadMarker,
) -> Retained<NSTextField> {
    let title = add_label(content, name, rect(x, 156.0, 80.0, 16.0), mtm);
    let percent = add_label(content, ns_string!("—"), rect(x, 127.0, 70.0, 29.0), mtm);
    unsafe {
        title.setFont(Some(&theme::mono_font(10.0)));
        title.setTextColor(Some(color));
        percent.setFont(Some(&theme::mono_font(23.0)));
        percent.setTextColor(Some(color));
    }
    percent
}

fn set_percent(field: &NSTextField, percent: Option<f64>) {
    let Some(percent) = percent else {
        unsafe { field.setStringValue(ns_string!("—")) };
        return;
    };
    unsafe { field.setStringValue(&NSString::from_str(&format!("{percent:.0}%"))) };
}

fn add_label(
    content: &NSView,
    value: &NSString,
    frame: NSRect,
    mtm: MainThreadMarker,
) -> Retained<NSTextField> {
    unsafe {
        let label = NSTextField::labelWithString(value, mtm);
        label.setFrame(frame);
        content.addSubview(&label);
        label
    }
}

fn rect(x: f64, y: f64, width: f64, height: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
}
