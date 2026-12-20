# flowcut-rs

Rust spike for the flowcut probe/plan core. It reads a video with ffprobe and
prints a JSON plan with source fps/duration/frame count and a target-fps plan.

This is a spike, not production. The ffmpeg and RIFE engines are not ported yet.

Verified locally: `cargo test` passes 3 unit tests (FPS parsing edge cases).

## Build and test

```bash
cargo build --release
cargo test
```

## Usage

```bash
cargo run -- probe input.mp4
cargo run -- plan input.mp4 --fps 120 --width 1920 --height 1080
```

`ffprobe` must be on PATH. Output includes the source file path, so do not publish
local clips or paths from private test runs.

No license file is included; public visibility is not a reuse license.
