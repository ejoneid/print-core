//! Client for Bambu Lab printers in LAN mode.
//!
//! A printer exposes two services, both authenticated as user `bblp` with the
//! printer's access code:
//!
//! - MQTT over TLS on port 8883 ([`MqttClient`]): status reports and commands.
//! - Implicit FTPS on port 990 ([`FtpClient`]): files on the SD card.

// The todo!() stubs don't use their arguments yet. Remove once they're implemented.
#![allow(unused_variables, dead_code)]

mod config;
mod error;
mod ftp;
mod mqtt;
mod tls;

pub use config::PrinterConfig;
pub use error::{Error, Result};
pub use ftp::{FileEntry, FtpClient};
pub use mqtt::{Command, MqttClient, PrinterState, PrinterStatus, StartPrint};
