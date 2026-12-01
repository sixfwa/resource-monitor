use objc2::rc::Retained;
use objc2_app_kit::{NSColor, NSFont, NSFontWeightMedium, NSFontWeightSemibold};
use objc2_foundation::ns_string;

pub(super) fn window_background() -> Retained<NSColor> {
    gray(0.0, 0.84)
}

pub(super) fn title_text() -> Retained<NSColor> {
    gray(0.93, 1.0)
}

pub(super) fn muted_text() -> Retained<NSColor> {
    gray(0.65, 1.0)
}

pub(super) fn grid_color() -> Retained<NSColor> {
    gray(1.0, 0.15)
}

pub(super) fn series_colors() -> [Retained<NSColor>; 2] {
    [gray(0.96, 1.0), gray(0.67, 1.0)]
}

pub(super) fn title_font() -> Retained<NSFont> {
    unsafe {
        NSFont::fontWithName_size(ns_string!("Geist-SemiBold"), 13.0)
            .unwrap_or_else(|| NSFont::systemFontOfSize_weight(13.0, NSFontWeightSemibold))
    }
}

pub(super) fn mono_font(size: f64) -> Retained<NSFont> {
    unsafe {
        NSFont::fontWithName_size(ns_string!("GeistMono-Medium"), size)
            .unwrap_or_else(|| NSFont::monospacedSystemFontOfSize_weight(size, NSFontWeightMedium))
    }
}

fn gray(white: f64, alpha: f64) -> Retained<NSColor> {
    unsafe { NSColor::colorWithWhite_alpha(white, alpha) }
}
