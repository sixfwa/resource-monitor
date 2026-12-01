# Resource Monitor

A small macOS desktop widget written in Rust. A scrolling chart shows the last 60 seconds of CPU and memory usage on a 0–100% scale. Readings refresh once a second, and the widget also shows current memory use in GiB. The window floats above other windows, and you can drag it by the title bar. Choose **Resource Monitor → Quit Resource Monitor** in the macOS menu bar or press **⌘Q** to quit.

The translucent black window uses a solid white CPU trace and a dashed gray memory trace. The widget uses Geist and Geist Mono when installed, with macOS system fonts as fallbacks.

## Run from source

With Rust and the Xcode Command Line Tools installed, run from this directory.

```sh
cargo run --locked
```

## Build a Finder app

```sh
sh build-app.sh
open 'target/Resource Monitor.app'
```

The build creates a `.app` for your Mac's architecture. You can move it to Applications and open it from Finder. All system readings stay on your Mac.

## Code layout

- App startup, refresh timer, and Quit menu. [`src/main.rs`](src/main.rs)
- CPU and memory sampling. [`src/metrics.rs`](src/metrics.rs)
- Window layout and display updates. [`src/widget/mod.rs`](src/widget/mod.rs)
- Chart drawing and 60-second history. [`src/widget/chart.rs`](src/widget/chart.rs)
- Colors, transparency, and fonts. [`src/widget/theme.rs`](src/widget/theme.rs)
- Memory unit tests. [`src/metrics/tests.rs`](src/metrics/tests.rs)
- Chart unit tests. [`src/widget/chart/tests.rs`](src/widget/chart/tests.rs)

## License

[MIT](LICENSE)
