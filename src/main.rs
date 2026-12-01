mod chart;

use std::cell::RefCell;

use block2::RcBlock;
use chart::{UsageChart, HISTORY};
use objc2::rc::Retained;
use objc2::sel;
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameDarkAqua, NSApplication,
    NSApplicationActivationPolicy, NSBackingStoreType, NSBox, NSBoxType, NSColor,
    NSFloatingWindowLevel, NSFont, NSFontWeightMedium, NSFontWeightSemibold, NSMenu, NSMenuItem,
    NSScreen, NSTextAlignment, NSTextField, NSTitlebarSeparatorStyle, NSView, NSWindow,
    NSWindowButton, NSWindowStyleMask, NSWindowTitleVisibility,
};
use objc2_foundation::{
    ns_string, MainThreadMarker, NSPoint, NSRect, NSRunLoop, NSRunLoopCommonModes, NSSize,
    NSString, NSTimer,
};
use sysinfo::{MemoryRefreshKind, System};

const WIDTH: f64 = 320.0;
const HEIGHT: f64 = 216.0;
const INSET: f64 = 18.0;
const GIB: f64 = (1_u64 << 30) as f64;
const WINDOW_OPACITY: f64 = 0.84;

fn main() {
    let mtm = MainThreadMarker::new().expect("AppKit requires the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    set_quit_menu(&app, mtm);

    unsafe { app.finishLaunching() };
    let window = make_window(mtm);
    let content = window.contentView().expect("window has a content view");
    add_header(&content, mtm);
    let [cpu_color, memory_color] = chart::series_colors();
    let cpu = reading(&content, ns_string!("CPU"), INSET, &cpu_color, mtm);
    let memory = reading(&content, ns_string!("MEMORY"), 140.0, &memory_color, mtm);
    let memory_detail = label(
        &content,
        ns_string!("—"),
        rect(184.0, 156.0, WIDTH - INSET - 184.0, 16.0),
        mtm,
    );
    unsafe {
        memory_detail.setFont(Some(&mono_font(10.0)));
        memory_detail.setTextColor(Some(&gray(0.65)));
        memory_detail.setAlignment(NSTextAlignment::Right);
    }
    let chart = add_chart(&content, mtm);

    let present_sample = move |system: &mut System, cpu_usage: Option<f64>| {
        let memory_usage = update_memory(system, &memory_detail);
        set_percent(&cpu, cpu_usage);
        set_percent(&memory, memory_usage);
        chart.push(cpu_usage, memory_usage);
    };

    let mut system = System::new();
    system.refresh_cpu_usage();
    present_sample(&mut system, None);
    let system = RefCell::new(system);
    let tick = RcBlock::new(move |_| {
        let mut system = system.borrow_mut();
        system.refresh_cpu_usage();
        let cpu_usage = f64::from(system.global_cpu_usage()).clamp(0.0, 100.0);
        present_sample(&mut system, Some(cpu_usage));
    });

    unsafe {
        let timer = NSTimer::timerWithTimeInterval_repeats_block(1.0, true, &tick);
        timer.setTolerance(0.1);
        NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
        window.makeKeyAndOrderFront(None);
        app.run();
        timer.invalidate();
    }
}

fn set_quit_menu(app: &NSApplication, mtm: MainThreadMarker) {
    let menu = NSMenu::new(mtm);
    let app_item = NSMenuItem::new(mtm);
    let app_menu = NSMenu::new(mtm);

    // NSApplication handles terminate: through the standard menu responder chain.
    unsafe {
        app_menu.addItemWithTitle_action_keyEquivalent(
            ns_string!("Quit Resource Monitor"),
            Some(sel!(terminate:)),
            ns_string!("q"),
        );
    }
    app_item.setSubmenu(Some(&app_menu));
    menu.addItem(&app_item);
    app.setMainMenu(Some(&menu));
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
        window.setBackgroundColor(Some(&NSColor::colorWithWhite_alpha(0.0, WINDOW_OPACITY)));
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
    let title = label(
        content,
        ns_string!("Resource Monitor"),
        rect(INSET, HEIGHT - 28.0, WIDTH - 2.0 * INSET, 18.0),
        mtm,
    );
    unsafe {
        let font = NSFont::fontWithName_size(ns_string!("Geist-SemiBold"), 13.0)
            .unwrap_or_else(|| NSFont::systemFontOfSize_weight(13.0, NSFontWeightSemibold));
        title.setFont(Some(&font));
        title.setTextColor(Some(&gray(0.93)));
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
    let text = label(content, value, frame, mtm);
    unsafe {
        text.setFont(Some(&mono_font(10.0)));
        text.setTextColor(Some(&gray(0.65)));
    }
    text
}

fn reading(
    content: &NSView,
    name: &NSString,
    x: f64,
    color: &NSColor,
    mtm: MainThreadMarker,
) -> Retained<NSTextField> {
    let title = label(content, name, rect(x, 156.0, 80.0, 16.0), mtm);
    let percent = label(content, ns_string!("—"), rect(x, 127.0, 70.0, 29.0), mtm);
    unsafe {
        title.setFont(Some(&mono_font(10.0)));
        title.setTextColor(Some(color));
        percent.setFont(Some(&mono_font(23.0)));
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

fn update_memory(system: &mut System, detail: &NSTextField) -> Option<f64> {
    system.refresh_memory_specifics(MemoryRefreshKind::new().with_ram());
    let total = system.total_memory();
    if total == 0 {
        return None;
    }

    let used = system.used_memory().min(total) as f64;
    let total = total as f64;
    let amount = format!("{:.1} / {:.1} GiB", used / GIB, total / GIB);
    unsafe { detail.setStringValue(&NSString::from_str(&amount)) };
    Some(100.0 * used / total)
}

fn label(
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

fn gray(white: f64) -> Retained<NSColor> {
    unsafe { NSColor::colorWithWhite_alpha(white, 1.0) }
}

fn mono_font(size: f64) -> Retained<NSFont> {
    unsafe {
        NSFont::fontWithName_size(ns_string!("GeistMono-Medium"), size)
            .unwrap_or_else(|| NSFont::monospacedSystemFontOfSize_weight(size, NSFontWeightMedium))
    }
}
