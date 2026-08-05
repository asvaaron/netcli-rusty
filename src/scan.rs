use crate::interfaces::guess_local_v4_prefix;
use anyhow::Result;
use comfy_table::Table;
use futures_util::future::join_all;
use std::process::Stdio;
use tokio::process::Command;

/// Scans the local /24 subnet for hosts that respond to a single ping.
///
/// We shell out to the system `ping` binary rather than building raw
/// ICMP sockets ourselves — raw sockets need elevated privileges on most
/// systems, and shelling out keeps this approachable for a first project.
/// The interesting Rust part here is firing off 254 pings *concurrently*
/// with `tokio::spawn` instead of waiting on them one at a time.
pub async fn run(timeout_ms: u64) -> Result<()> {
    let prefix = guess_local_v4_prefix()?;
    println!("Scanning {prefix}.0/24 (timeout: {timeout_ms}ms per host)...\n");

    let mut tasks = Vec::with_capacity(254);
    for last_octet in 1..=254u8 {
        let ip = format!("{prefix}.{last_octet}");
        tasks.push(tokio::spawn(
            async move { (ip.clone(), ping_once(&ip, timeout_ms).await) },
        ));
    }

    let results = join_all(tasks).await;

    let mut table = Table::new();
    table.set_header(vec!["IP Address", "Status"]);

    let mut alive_count = 0;
    for res in results {
        if let Ok((ip, alive)) = res {
            if alive {
                alive_count += 1;
                table.add_row(vec![ip, "up".to_string()]);
            }
        }
    }

    println!("{table}");
    println!("\n{alive_count} host(s) responded.");

    Ok(())
}

/// Runs a single OS-level ping against `ip`, returning true if it
/// responded within the timeout. Flags differ between Windows and
/// Unix-likes, hence the two `#[cfg(...)]` branches.
async fn ping_once(ip: &str, timeout_ms: u64) -> bool {
    let timeout_secs = ((timeout_ms as f64) / 1000.0).max(1.0) as u32;

    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = Command::new("ping");
        c.args(["-n", "1", "-w", &timeout_ms.to_string(), ip]);
        c
    };

    #[cfg(not(target_os = "windows"))]
    let mut cmd = {
        let mut c = Command::new("ping");
        c.args(["-c", "1", "-W", &timeout_secs.to_string(), ip]);
        c
    };

    cmd.stdout(Stdio::null()).stderr(Stdio::null());

    match cmd.status().await {
        Ok(status) => status.success(),
        Err(_) => false,
    }
}
