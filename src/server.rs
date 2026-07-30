use serde::Deserialize;
use std::time::Instant;
use crate::spinner::Spinner;

#[derive(Deserialize)]
pub struct OoklaServer {
    pub url: String,
    pub name: String,
    pub sponsor: String,
    pub id: String,
    pub host: Option<String>,
}

pub struct Server {
    pub name: String,
    pub sponsor: String,
    pub id: String,
    pub upload_url: String,
    pub latency_ms: f64,
}

pub fn fetch_servers() -> Result<Vec<OoklaServer>, String> {
    let out = std::process::Command::new("curl")
        .args(["-s", "https://www.speedtest.net/api/js/servers?engine=js"])
        .output()
        .map_err(|e| format!("curl: {e}"))?;

    if !out.status.success() {
        return Err("failed to fetch server list".into());
    }

    let raw: Vec<OoklaServer> = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("json: {e}"))?;

    Ok(raw)
}

pub fn find_fastest(servers: &[OoklaServer]) -> Result<Server, String> {
    let sp = Spinner::start("Probing servers");
    let mut fastest: Option<Server> = None;

    for s in servers.iter().take(15) {
        let host = s.host.as_deref().unwrap_or("");
        if host.is_empty() {
            continue;
        }
        let ping_host = host.split(':').next().unwrap_or(host);

        let mut total = 0.0;
        let mut ok = 0;
        for _ in 0..3 {
            let out = std::process::Command::new("curl")
                .args([
                    "-s", "-o", "/dev/null", "-w", "%{time_connect}",
                    "--max-time", "3",
                    &format!("http://{ping_host}:8080/latency.txt"),
                ])
                .output()
                .ok();
            if let Some(o) = out {
                if o.status.success() {
                    if let Ok(v) = String::from_utf8_lossy(&o.stdout).trim().parse::<f64>() {
                        total += v;
                        ok += 1;
                    }
                }
            }
            if ok == 0 {
                let t2 = Instant::now();
                let _ = std::process::Command::new("curl")
                    .args([
                        "-s", "-o", "/dev/null",
                        "--max-time", "3",
                        "--connect-timeout", "3",
                        &format!("http://{ping_host}:8080/"),
                    ])
                    .output();
                total += t2.elapsed().as_secs_f64();
                ok += 1;
            }
        }

        let avg = if ok > 0 { total / ok as f64 } else { 999.0 };
        let ms = avg * 1000.0;

        if fastest.is_none() || ms < fastest.as_ref().unwrap().latency_ms {
            fastest = Some(Server {
                name: s.name.clone(),
                sponsor: s.sponsor.clone(),
                id: s.id.clone(),
                upload_url: s.url.clone(),
                latency_ms: ms,
            });
        }
    }

    match &fastest {
        Some(s) => sp.done_msg(&format!("  Fastest: {} - {} ({:.0} ms)", s.sponsor, s.name, s.latency_ms)),
        None => sp.stop(),
    }

    fastest.ok_or_else(|| "no servers reachable".into())
}
