mod isp;
mod latency;
mod server;
mod speed;
mod spinner;

use std::time::Instant;

fn main() {
    println!("Speedtest by glasscode\n");

    let start = Instant::now();
    let isp_name = isp::detect_isp().unwrap_or_else(|_| "Unknown".into());

    println!("Finding fastest server...");

    match find_server() {
        Ok(s) => run_tests(&s.sponsor, &s.name, &s.id, &s.upload_url, &isp_name),
        Err(e) => {
            println!("  Server discovery: {e}, using fallback.");
            run_tests("Cloudflare", "Anycast", "", "", &isp_name);
        }
    }

    println!("\nFinished in {:.1}s", start.elapsed().as_secs_f64());
}

fn run_tests(sponsor: &str, location: &str, id: &str, upload_url: &str, isp: &str) {
    println!("      Server: {} - {} (id: {})", sponsor, location, id);
    println!("         ISP: {}", isp);

    // Idle latency
    let idle = latency::measure_idle("1.1.1.1", 10);
    match &idle {
        Ok(l) => println!(
            "Idle Latency: {:>8.2} ms   (jitter: {:.2}ms, low: {:.2}ms, high: {:.2}ms)",
            l.avg_ms, l.jitter_ms, l.min_ms, l.max_ms
        ),
        Err(_) => println!("Idle Latency: N/A"),
    }

    // Quick speed probe to pick adaptive sizes
    let sp = spinner::Spinner::start("Measuring");
    let est = speed::probe_speed();
    let dl_size = pick_dl_size(est);
    let ul_size = pick_ul_size(est);
    sp.done_msg(&format!(
        "  Estimated: {:.1} Mbps (testing {} MB down / {} KB up)",
        est,
        dl_size / 1_000_000,
        ul_size / 1000,
    ));

    // Download
    match speed::test_download(dl_size) {
        Ok(r) => {
            println!(
                "    Download: {:>8.2} Mbps (data used: {:.1} MB)",
                r.mbps, r.data_mb
            );
            println!(
                "               {:>8.2} ms   (jitter: {:.2}ms, low: {:.2}ms, high: {:.2}ms)",
                r.latency.avg_ms, r.latency.jitter_ms, r.latency.min_ms, r.latency.max_ms
            );
        }
        Err(e) => println!("    Download: error  ({e})"),
    }

    // Upload
    if upload_url.is_empty() {
        match speed::test_upload("https://httpbin.org/anything", ul_size) {
            Ok(r) => {
                println!(
                    "      Upload: {:>8.2} Mbps (data used: {:.1} MB)",
                    r.mbps, r.data_mb
                );
                println!(
                    "               {:>8.2} ms   (jitter: {:.2}ms, low: {:.2}ms, high: {:.2}ms)",
                    r.latency.avg_ms, r.latency.jitter_ms, r.latency.min_ms, r.latency.max_ms
                );
            }
            Err(e) => println!("      Upload: error  ({e})"),
        }
    } else {
        match speed::test_upload(upload_url, ul_size) {
            Ok(r) => {
                println!(
                    "      Upload: {:>8.2} Mbps (data used: {:.1} MB)",
                    r.mbps, r.data_mb
                );
                println!(
                    "               {:>8.2} ms   (jitter: {:.2}ms, low: {:.2}ms, high: {:.2}ms)",
                    r.latency.avg_ms, r.latency.jitter_ms, r.latency.min_ms, r.latency.max_ms
                );
            }
            Err(_) => {
                // fallback to httpbin
                match speed::test_upload("https://httpbin.org/anything", ul_size) {
                    Ok(r) => {
                        println!(
                            "      Upload: {:>8.2} Mbps (data used: {:.1} MB)",
                            r.mbps, r.data_mb
                        );
                        println!(
                            "               {:>8.2} ms   (jitter: {:.2}ms, low: {:.2}ms, high: {:.2}ms)",
                            r.latency.avg_ms, r.latency.jitter_ms, r.latency.min_ms, r.latency.max_ms
                        );
                    }
                    Err(e) => println!("      Upload: error  ({e})"),
                }
            }
        }
    }

    // Packet loss
    match &idle {
        Ok(l) if l.loss_pct >= 0.0 => println!(" Packet Loss:   {:.1}%", l.loss_pct),
        _ => println!(" Packet Loss: Not available."),
    }
}

fn pick_dl_size(est_mbps: f64) -> u64 {
    if est_mbps < 3.0 { 3_000_000 }
    else if est_mbps < 10.0 { 10_000_000 }
    else if est_mbps < 50.0 { 25_000_000 }
    else { 50_000_000 }
}

fn pick_ul_size(est_mbps: f64) -> usize {
    if est_mbps < 1.0 { 200_000 }
    else if est_mbps < 5.0 { 500_000 }
    else if est_mbps < 20.0 { 1_000_000 }
    else { 5_000_000 }
}

fn find_server() -> Result<server::Server, String> {
    let servers = server::fetch_servers()?;
    if servers.is_empty() {
        return Err("no servers returned".into());
    }
    server::find_fastest(&servers)
}
