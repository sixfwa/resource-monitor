mod metrics;
mod widget;

use std::cell::RefCell;

use block2::RcBlock;
use objc2::sel;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSMenu, NSMenuItem};
use objc2_foundation::{ns_string, MainThreadMarker, NSRunLoop, NSRunLoopCommonModes, NSTimer};

use metrics::MetricsSampler;
use widget::Widget;

const SAMPLE_INTERVAL_SECONDS: f64 = 1.0;
const TIMER_TOLERANCE_SECONDS: f64 = 0.1;

fn main() {
    let mtm = MainThreadMarker::new().expect("AppKit requires the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    set_quit_menu(&app, mtm);
    unsafe { app.finishLaunching() };

    let widget = Widget::new(mtm);
    let (sampler, initial_reading) = MetricsSampler::start();
    widget.update(&initial_reading);
    widget.show();

    let sampler = RefCell::new(sampler);
    let tick = RcBlock::new(move |_| {
        let reading = sampler.borrow_mut().sample();
        widget.update(&reading);
    });

    unsafe {
        let timer =
            NSTimer::timerWithTimeInterval_repeats_block(SAMPLE_INTERVAL_SECONDS, true, &tick);
        timer.setTolerance(TIMER_TOLERANCE_SECONDS);
        NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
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
