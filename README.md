# internetspeedchecker-rust

A command-line internet speed test tool written in Rust. Mirrors Ookla Speedtest CLI output format — server discovery, ISP detection, latency/jitter, concurrent download & upload measurement, packet loss.

## Features

- **Server discovery** — fetches Ookla server list, probes top 15 for lowest latency
- **ISP detection** — resolves provider via ipinfo.io
- **Idle latency** — average, jitter, min/max, packet loss via ping
- **Download test** — Cloudflare-backed, adaptive sizing based on quick probe
- **Upload test** — real Ookla server upload endpoint (not httpbin)
- **Concurrent latency** — ping runs in background during speed tests
- **Progress indicators** — spinner during probing, curl progress bars during transfers

## Usage

```bash
cargo run --release
```

Or use the pre-built binary:

```bash
./target/release/internetspeedchecker
```

## Sample output

```
Speedtest by glasscode

Finding fastest server...
  Fastest: MyManga Networks - Nairobi (34 ms)
      Server: MyManga Networks - Nairobi (id: 51534)
         ISP: Space Exploration Technologies Corporation
Idle Latency:   105.37 ms   (jitter: 6.41ms, low: 93.26ms, high: 118.22ms)
  Estimated: 3.6 Mbps (testing 10 MB down / 500 KB up)
    Download:     2.86 Mbps (data used: 10.0 MB)
                 694.68 ms   (jitter: 701.70ms, low: 96.47ms, high: 4984.45ms)
      Upload:    10.25 Mbps (data used: 0.5 MB)
                 175.47 ms   (jitter: 90.45ms, low: 93.45ms, high: 535.49ms)
 Packet Loss:   0.0%

Finished in 108.1s
```

## Adaptive sizing

A quick 500 KB probe estimates your connection speed, then picks an appropriate test size:

| Estimate      | Download | Upload |
|---------------|----------|--------|
| < 3 Mbps      | 3 MB     | 200 KB |
| < 10 Mbps     | 10 MB    | 500 KB |
| < 50 Mbps     | 25 MB    | 1 MB   |
| ≥ 50 Mbps     | 50 MB    | 5 MB   |

## Dependencies

- `curl` (must be installed on the system)
- `ping` (built-in on macOS/Linux)

Rust crates: `serde`, `serde_json`
