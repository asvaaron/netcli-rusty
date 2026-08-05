use anyhow::Result;
use futures_util::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use std::time::Instant;

/// Downloads a file from `url` and reports the effective throughput.
///
/// This is a simplified speedtest: real tools (like Ookla's) use
/// multiple parallel connections and separate upload/download/ping
/// phases. This version measures single-stream download speed only,
/// which is enough to learn the async-streaming pattern in Rust —
/// reading a response body chunk-by-chunk instead of buffering it all
/// in memory at once.
pub async fn run(url: &str) -> Result<()> {
    println!("Downloading from {url} ...\n");

    let client = reqwest::Client::new();
    let response = client.get(url).send().await?;

    let total_size = response.content_length();

    let pb = ProgressBar::new(total_size.unwrap_or(0));
    if total_size.is_some() {
        pb.set_style(
            ProgressStyle::with_template(
                "{spinner} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({bytes_per_sec})",
            )?
            .progress_chars("#>-"),
        );
    } else {
        pb.set_style(ProgressStyle::with_template(
            "{spinner} downloaded {bytes} ({bytes_per_sec})",
        )?);
    }

    let start = Instant::now();
    let mut downloaded: u64 = 0;
    let mut stream = response.bytes_stream();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        downloaded += chunk.len() as u64;
        pb.set_position(downloaded);
    }

    let elapsed = start.elapsed().as_secs_f64();
    pb.finish_and_clear();

    let mb = downloaded as f64 / 1_000_000.0;
    let mbps = (downloaded as f64 * 8.0) / 1_000_000.0 / elapsed;

    println!("Downloaded {mb:.2} MB in {elapsed:.2}s");
    println!("Average speed: {mbps:.2} Mbps");

    Ok(())
}
