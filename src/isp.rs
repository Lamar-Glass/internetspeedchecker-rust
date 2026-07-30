use serde::Deserialize;

#[derive(Deserialize)]
pub struct IpInfo {
    pub org: String,
    #[allow(dead_code)]
    pub city: Option<String>,
    #[allow(dead_code)]
    pub country: Option<String>,
}

pub fn detect_isp() -> Result<String, String> {
    let out = run_curl(&["-s", "https://ipinfo.io/json"])?;
    let info: IpInfo = serde_json::from_str(&out).map_err(|e| format!("json: {e}"))?;
    let name = info.org.split("AS").last().unwrap_or(&info.org);
    // Format is like "AS14593 Space Exploration Technologies Corporation"
    let name = name.trim_start_matches(|c: char| c.is_digit(10) || c == ' ').trim();
    Ok(name.to_string())
}

fn run_curl(args: &[&str]) -> Result<String, String> {
    let out = std::process::Command::new("curl")
        .args(args)
        .output()
        .map_err(|e| format!("curl: {e}"))?;
    if !out.status.success() {
        return Err("request failed".into());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
