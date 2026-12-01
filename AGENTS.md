# Resource Monitor

Resource Monitor is a Rust and AppKit desktop widget for macOS. `src/main.rs`
owns the refresh timer and Quit menu. `src/metrics.rs` collects CPU and
memory readings. `src/widget/mod.rs` updates the window, `src/widget/theme.rs`
styles it, and `src/widget/chart.rs` draws the traces and retains 60 seconds
of samples. Unit tests live in `src/metrics/tests.rs` and
`src/widget/chart/tests.rs`. Use synthetic timestamps in chart tests.

On macOS with stable Rust, rustfmt, and the Xcode Command Line Tools, run:

```sh
cargo fmt --all -- --check
cargo test --locked
sh build-app.sh
codesign --verify --strict 'target/Resource Monitor.app'
```

On Linux, report source inspection, `git diff --check`, and any formatting
check that actually ran. The AppKit-linked tests, `.app` build, and signature
verification require macOS. On a PR, use the **macOS build and tests** job
result for the current head commit as native verification.

For a smoke test, download the `resource-monitor-macos` artifact, extract
`Resource Monitor.zip`, and open `Resource Monitor.app` on an Apple Silicon
Mac. Confirm that the widget renders, refreshes, and quits with **⌘Q**.
