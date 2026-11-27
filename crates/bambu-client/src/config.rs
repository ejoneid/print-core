use std::fmt;

/// Username for both MQTT and FTPS. The password is the access code.
pub(crate) const USERNAME: &str = "bblp";

/// Connection details for one printer, as shown on its screen.
#[derive(Clone)]
pub struct PrinterConfig {
    /// IP address or hostname of the printer.
    pub host: String,
    /// Serial number. Part of the MQTT topic names.
    pub serial: String,
    /// LAN access code.
    pub access_code: String,
}

impl PrinterConfig {
    pub fn new(
        host: impl Into<String>,
        serial: impl Into<String>,
        access_code: impl Into<String>,
    ) -> Self {
        Self {
            host: host.into(),
            serial: serial.into(),
            access_code: access_code.into(),
        }
    }
}

// Keeps the access code out of logs.
impl fmt::Debug for PrinterConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PrinterConfig")
            .field("host", &self.host)
            .field("serial", &self.serial)
            .field("access_code", &"<redacted>")
            .finish()
    }
}
