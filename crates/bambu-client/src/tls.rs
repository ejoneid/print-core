use std::sync::Arc;

use rustls::ClientConfig;

use crate::{PrinterConfig, Result};

/// Builds the rustls config shared by the MQTT and FTPS connections.
///
/// The printer's certificate is signed by Bambu Lab's own CA, not a public
/// one, and doesn't name the IP address you connect to. rustls' default
/// verifier checks both, so it rejects the printer even with Bambu's CA
/// loaded. rumqttc always checks against the host from [`PrinterConfig`];
/// suppaftp checks against the `domain` you pass it.
///
/// So this needs a custom [`rustls::client::danger::ServerCertVerifier`],
/// either one that accepts any certificate (what most LAN-mode clients do) or
/// one that checks the chain against Bambu's CA and skips the name check. To
/// see what your printer presents:
///
/// ```text
/// openssl s_client -connect <printer-ip>:8883 -showcerts
/// ```
///
/// Start from `ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))`
/// so the config doesn't depend on a process-wide default provider.
pub(crate) fn client_config(config: &PrinterConfig) -> Result<Arc<ClientConfig>> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();
}
