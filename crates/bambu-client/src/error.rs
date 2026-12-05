#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("MQTT request failed: {0}")]
    Mqtt(#[from] rumqttc::ClientError),
    #[error("FTP error: {0}")]
    Ftp(#[from] suppaftp::FtpError),
    #[error("TLS error: {0}")]
    Tls(#[from] rustls::Error),
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
