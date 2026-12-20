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

## License

MIT. Copyright (c) 2026 sorheimbuild. You may use, modify, and distribute the
code, including commercially, provided you keep the copyright and permission
notice (`LICENSE`). That notice is the acknowledgment requirement. There is no
warranty; see `LICENSE` for the full text.

This applies to the original Rust spike. Third-party dependencies such as
serde_json retain their own licenses.
