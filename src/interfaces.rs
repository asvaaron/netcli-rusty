use anyhow::Result;
use comfy_table::Table;

/// Lists all local network interfaces along with their IP addresses.
///
/// This is a good "first module" to write: no networking calls, no
/// concurrency, just learning how a crate's API + error handling works.
pub fn list() -> Result<()> {
    let addrs = if_addrs::get_if_addrs()?;

    let mut table = Table::new();
    table.set_header(vec!["Interface", "IP Address", "Loopback"]);

    for iface in &addrs {
        table.add_row(vec![
            iface.name.clone(),
            iface.ip().to_string(),
            iface.is_loopback().to_string(),
        ]);
    }

    println!("{table}");
    Ok(())
}

/// Given the machine's local IPv4 address, returns the "x.y.z" prefix so
/// scan.rs can sweep 1..254 on that subnet.
///
/// This intentionally assumes a /24 network — that covers the vast
/// majority of home/office LANs, and keeps this first version simple.
/// A good next step once you're comfortable: read the real subnet mask
/// from `if_addrs` and compute the prefix length properly.
pub fn guess_local_v4_prefix() -> Result<String> {
    let addrs = if_addrs::get_if_addrs()?;

    let candidate = addrs
        .into_iter()
        .find(|a| !a.is_loopback() && a.ip().is_ipv4())
        .ok_or_else(|| anyhow::anyhow!("no non-loopback IPv4 interface found"))?;

    let ip = candidate.ip().to_string();
    let parts: Vec<&str> = ip.split('.').collect();
    if parts.len() != 4 {
        anyhow::bail!("unexpected IPv4 format: {ip}");
    }

    Ok(format!("{}.{}.{}", parts[0], parts[1], parts[2]))
}
