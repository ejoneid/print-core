//! Lists a directory on the printer over FTPS (`/cache` by default).
//!
//! ```text
//! PRINTER_IP=… PRINTER_SERIAL=… PRINTER_ACCESS_CODE=… cargo run -p bambu-client --example files -- /
//! ```

use std::env;

use bambu_client::{FtpClient, PrinterConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = PrinterConfig::new(
        env::var("PRINTER_IP")?,
        env::var("PRINTER_SERIAL")?,
        env::var("PRINTER_ACCESS_CODE")?,
    );
    let dir = env::args().nth(1).unwrap_or_else(|| "/cache".into());

    for entry in FtpClient::new(&config).list(&dir).await? {
        println!(
            "{:>10} {}{}",
            entry.size,
            entry.name,
            if entry.is_dir { "/" } else { "" }
        );
    }

    Ok(())
}
