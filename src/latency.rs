pub struct LatencyResult {
    pub avg_ms: f64,
    pub jitter_ms: f64,
    pub min_ms: f64,
    pub max_ms: f64,
    pub loss_pct: f64,
    #[allow(dead_code)]
    pub all_samples: Vec<f64>,
}

impl LatencyResult {
    pub fn empty() -> Self {
        LatencyResult {
            avg_ms: 0.0,
            jitter_ms: 0.0,
            min_ms: 0.0,
            max_ms: 0.0,
            loss_pct: 0.0,
            all_samples: vec![],
        }
    }
}

pub fn measure_idle(host: &str, count: u32) -> Result<LatencyResult, String> {
    let samples = run_ping(host, count)?;
    if samples.is_empty() {
        return Err("no responses".into());
    }
    compute_stats(&samples)
}

pub fn measure_concurrent(host: &str, duration_secs: u64) -> LatencyResult {
    let count = std::cmp::max(duration_secs as u32 * 2, 5);
    match run_ping(host, count) {
        Ok(ref samples) if !samples.is_empty() => {
            compute_stats(samples).unwrap_or_else(|_| LatencyResult::empty())
        }
        _ => LatencyResult::empty(),
    }
}

fn run_ping(host: &str, count: u32) -> Result<Vec<f64>, String> {
    let out = std::process::Command::new("ping")
        .args(["-c", &count.to_string(), "-i", "0.5", host])
        .output()
        .map_err(|e| format!("ping: {e}"))?;

    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut samples = Vec::new();

    for line in stdout.lines() {
        if let Some(rest) = line.split("time=").nth(1) {
            let val = rest.split_whitespace().next().unwrap_or("");
            if let Ok(v) = val.parse::<f64>() {
                samples.push(v);
            }
        }
    }

    Ok(samples)
}

fn compute_stats(samples: &[f64]) -> Result<LatencyResult, String> {
    if samples.is_empty() {
        return Err("no ping responses".into());
    }
    let n = samples.len() as f64;
    let sum: f64 = samples.iter().sum();
    let avg = sum / n;
    let min = samples.iter().cloned().fold(f64::MAX, f64::min);
    let max = samples.iter().cloned().fold(f64::MIN, f64::max);
    let jitter: f64 = samples.iter().map(|v| (v - avg).abs()).sum::<f64>() / n;

    Ok(LatencyResult {
        avg_ms: avg,
        jitter_ms: jitter,
        min_ms: min,
        max_ms: max,
        loss_pct: 0.0,
        all_samples: samples.to_vec(),
    })
}
