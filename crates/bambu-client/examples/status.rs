//! Connects over MQTT and prints the status on every change.
//!
//! ```text
//! PRINTER_IP=… PRINTER_SERIAL=… PRINTER_ACCESS_CODE=… cargo run -p bambu-client --example status
//! ```

use std::env;

use bambu_client::{MqttClient, PrinterConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = PrinterConfig::new(
        env::var("PRINTER_IP")?,
        env::var("PRINTER_SERIAL")?,
        env::var("PRINTER_ACCESS_CODE")?,
    );
    let client = MqttClient::connect(&config)?;

    let mut state = client.watch();
    while state.changed().await.is_ok() {
        let state = state.borrow_and_update().clone();
        println!("connected={} {:?}", state.connected, state.status()?);
    }

    Ok(())
}
