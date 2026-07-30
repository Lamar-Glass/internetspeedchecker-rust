use crate::latency::{measure_concurrent, LatencyResult};
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Instant;

const PING_HOST: &str = "1.1.1.1";

pub struct SpeedResult {
    pub mbps: f64,
    pub data_mb: f64,
    pub latency: LatencyResult,
}

pub fn probe_speed() -> f64 {
    let t = Instant::now();
    let out = Command::new("curl")
        .args([
            "-s", "-o", "-",
            "--max-time", "15",
            "https://speed.cloudflare.com/__down?bytes=500000",
        ])
        .output()
        .ok();
    let secs = t.elapsed().as_secs_f64();
    match out {
        Some(o) if secs > 0.0 => {
            o.stdout.len() as f64 * 8.0 / secs / 1_000_000.0
        }
        _ => 5.0,
    }
}

fn run_curl_progress(args: &[&str]) -> Result<(Vec<u8>, f64), String> {
    let t = Instant::now();
    let child = Command::new("curl")
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("spawn: {e}"))?;

    let out = child.wait_with_output().map_err(|e| format!("wait: {e}"))?;
    let secs = t.elapsed().as_secs_f64();

    if secs <= 0.0 {
        return Err("no time".into());
    }
    Ok((out.stdout, secs))
}

pub fn test_download(size_bytes: u64) -> Result<SpeedResult, String> {
    let url = format!("https://speed.cloudflare.com/__down?bytes={}", size_bytes);

    let (lat_tx, lat_rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let lat = measure_concurrent(PING_HOST, 30);
        let _ = lat_tx.send(lat);
    });

    let (data, secs) = run_curl_progress(
        &["--progress-bar", "-o", "-", "--max-time", "60", &url],
    )?;

    let _ = handle.join();
    let len = data.len() as f64;
    if len == 0.0 {
        return Err("empty response".into());
    }

    let mbps = len * 8.0 / secs / 1_000_000.0;
    let data_mb = len / 1_000_000.0;
    let latency = lat_rx.recv().unwrap_or_else(|_| LatencyResult::empty());
    Ok(SpeedResult { mbps, data_mb, latency })
}

pub fn test_upload(upload_url: &str, size_bytes: usize) -> Result<SpeedResult, String> {
    let (lat_tx, lat_rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let lat = measure_concurrent(PING_HOST, 30);
        let _ = lat_tx.send(lat);
    });

    let data: Vec<u8> = vec![b'X'; size_bytes];

    let t = Instant::now();
    let mut child = Command::new("curl")
        .args([
            "--progress-bar", "-o", "/dev/null",
            "--max-time", "60",
            "-X", "POST",
            "--data-binary", "@-",
            "-H", "Content-Type: application/octet-stream",
            upload_url,
        ])
        .stdin(Stdio::piped())
        .stderr(Stdio::inherit())
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| format!("spawn: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        // need mut for stdin write
        thread::spawn(move || {
            let _ = stdin.write_all(&data);
        });
    }

    let out = child.wait_with_output().map_err(|e| format!("wait: {e}"))?;
    let secs = t.elapsed().as_secs_f64();
    let _ = handle.join();

    if !out.status.success() {
        return upload_fallback(size_bytes);
    }
    if secs <= 0.0 {
        return Err("no data".into());
    }

    let mbps = size_bytes as f64 * 8.0 / secs / 1_000_000.0;
    let data_mb = size_bytes as f64 / 1_000_000.0;
    let latency = lat_rx.recv().unwrap_or_else(|_| LatencyResult::empty());
    Ok(SpeedResult { mbps, data_mb, latency })
}

fn upload_fallback(size_bytes: usize) -> Result<SpeedResult, String> {
    let (lat_tx, lat_rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let lat = measure_concurrent(PING_HOST, 30);
        let _ = lat_tx.send(lat);
    });

    let data: Vec<u8> = vec![b'X'; size_bytes];
    let tmp = std::env::temp_dir().join("gc-ul-fallback.bin");
    let _ = std::fs::write(&tmp, &data);

    let path = format!("@{}", tmp.display());
    let t = Instant::now();

    let child = Command::new("curl")
        .args([
            "--progress-bar", "-o", "/dev/null",
            "--max-time", "60",
            "-X", "POST",
            "--data-binary", &path,
            "-H", "Content-Type: application/octet-stream",
            "https://httpbin.org/anything",
        ])
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("spawn: {e}"))?;

    let out = child.wait_with_output().map_err(|e| format!("wait: {e}"))?;
    let _ = std::fs::remove_file(&tmp);
    let secs = t.elapsed().as_secs_f64();
    let _ = handle.join();

    if !out.status.success() {
        return Err(format!("upload failed, exit: {:?}", out.status.code()));
    }
    if secs <= 0.0 {
        return Err("no data".into());
    }

    let mbps = size_bytes as f64 * 8.0 / secs / 1_000_000.0;
    let data_mb = size_bytes as f64 / 1_000_000.0;
    let latency = lat_rx.recv().unwrap_or_else(|_| LatencyResult::empty());
    Ok(SpeedResult { mbps, data_mb, latency })
}
