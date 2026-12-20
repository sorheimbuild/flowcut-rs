use serde_json::{json, Value};
use std::env;
use std::process::Command;

fn parse_fps(value: &str) -> f64 {
    if value.is_empty() {
        return 0.0;
    }
    if let Some((num, den)) = value.split_once('/') {
        let denom: f64 = den.parse().unwrap_or(0.0);
        if denom == 0.0 {
            return 0.0;
        }
        num.parse().unwrap_or(0.0) / denom
    } else {
        value.parse().unwrap_or(0.0)
    }
}

fn as_f64(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::String(s)) => s.parse().unwrap_or(0.0),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        _ => 0.0,
    }
}

fn as_u64(value: Option<&Value>) -> u64 {
    match value {
        Some(Value::String(s)) => s.parse().unwrap_or(0),
        Some(Value::Number(n)) => n.as_u64().unwrap_or(0),
        _ => 0,
    }
}

fn probe(path: &str) -> Result<Value, String> {
    let output = Command::new("ffprobe")
        .args([
            "-v", "error",
            "-count_frames",
            "-show_format",
            "-show_streams",
            "-of", "json",
            path,
        ])
        .output()
        .map_err(|e| format!("ffprobe failed: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    serde_json::from_slice(&output.stdout).map_err(|e| format!("bad ffprobe json: {e}"))
}

fn video_stream<'a>(data: &'a Value) -> Result<&'a Value, String> {
    data.get("streams")
        .and_then(Value::as_array)
        .ok_or_else(|| "no streams in ffprobe output".to_string())?
        .iter()
        .find(|s| s.get("codec_type").and_then(Value::as_str) == Some("video"))
        .ok_or_else(|| "no video stream".to_string())
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("probe") => {
            let path = match args.get(2) {
                Some(p) => p,
                None => {
                    eprintln!("usage: flowcut-rs probe <file>");
                    std::process::exit(2);
                }
            };
            match probe(path) {
                Ok(value) => println!("{}", serde_json::to_string_pretty(&value).unwrap()),
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("plan") => {
            let path = match args.get(2) {
                Some(p) => p,
                None => {
                    eprintln!("usage: flowcut-rs plan <file> [--fps N] [--width N] [--height N]");
                    std::process::exit(2);
                }
            };
            let target_fps: f64 = arg_value(&args, "--fps")
                .and_then(|s| s.parse().ok())
                .unwrap_or(60.0);
            let width = arg_value(&args, "--width").and_then(|s| s.parse::<u64>().ok());
            let height = arg_value(&args, "--height").and_then(|s| s.parse::<u64>().ok());

            let data = match probe(path) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            };
            let video = match video_stream(&data) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            };

            let src_fps = parse_fps(video.get("avg_frame_rate").and_then(Value::as_str).unwrap_or("0/1"));
            let video_dur = as_f64(video.get("duration"));
            let dur = if video_dur > 0.0 {
                video_dur
            } else {
                as_f64(data.get("format").and_then(|f| f.get("duration")))
            };
            let source_w = video.get("width").and_then(Value::as_u64).unwrap_or(0);
            let source_h = video.get("height").and_then(Value::as_u64).unwrap_or(0);
            let source_frames = as_u64(video.get("nb_read_frames")).max(as_u64(video.get("nb_frames")));

            let interpolate = src_fps < target_fps - 0.01;
            let output_fps = if interpolate { target_fps } else { src_fps };
            let output_frames = (dur * output_fps).ceil() as u64;
            let upscale = match (width, height) {
                (Some(w), Some(h)) => w > source_w || h > source_h,
                _ => false,
            };

            let plan = json!({
                "source": {
                    "file": path,
                    "video_fps": src_fps,
                    "video_duration": dur,
                    "width": source_w,
                    "height": source_h,
                    "frames": source_frames
                },
                "target_fps": target_fps,
                "target_width": width,
                "target_height": height,
                "interpolate": interpolate,
                "upscale": upscale,
                "output_fps": output_fps,
                "output_frames_est": output_frames,
                "engine": if interpolate { "ffmpeg" } else { "none" },
                "note": "Rust spike plan only; ffmpeg/RIFE engines not ported yet"
            });
            println!("{}", serde_json::to_string_pretty(&plan).unwrap());
        }
        _ => {
            eprintln!("usage: flowcut-rs <probe|plan> [args]");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rational_fps() {
        assert!((parse_fps("30000/1001") - 29.97).abs() < 0.01);
    }

    #[test]
    fn parses_plain_fps() {
        assert_eq!(parse_fps("24"), 24.0);
    }

    #[test]
    fn handles_zero_denominator() {
        assert_eq!(parse_fps("24/0"), 0.0);
    }
}
