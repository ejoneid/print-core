//! MQTT connection to the broker running on the printer.
//!
//! The printer publishes reports on `device/{serial}/report` and accepts
//! commands on `device/{serial}/request`. Payloads are JSON objects with one
//! top-level key such as `print`, `pushing`, `info` or `system`.

mod command;
mod state;

pub use command::{Command, StartPrint};
pub use state::{PrinterState, PrinterStatus};

use std::time::Duration;

use rumqttc::{AsyncClient, EventLoop, MqttOptions, QoS, TlsConfiguration, Transport};
use tokio::sync::watch;

use crate::{PrinterConfig, Result, config::USERNAME, tls};

const PORT: u16 = 8883;

/// A full report is larger than rumqttc's default limit of 10 KiB.
const MAX_PACKET_SIZE: usize = 1024 * 1024;

/// Handle to the printer's MQTT broker.
///
/// Cheap to clone. A background task owns the connection, keeps the
/// [`PrinterState`] up to date and reconnects when the connection drops.
#[derive(Clone)]
pub struct MqttClient {
    client: AsyncClient,
    request_topic: String,
    state: watch::Receiver<PrinterState>,
}

impl MqttClient {
    /// Starts the connection in a background task and returns immediately.
    ///
    /// Must be called from within a tokio runtime. The printer doesn't have
    /// to be reachable yet: the task keeps retrying, and
    /// [`PrinterState::connected`] says whether the connection is up.
    pub fn connect(config: &PrinterConfig) -> Result<Self> {
        let mut options = MqttOptions::new(
            format!("print-core-{}", std::process::id()),
            &config.host,
            PORT,
        );
        options
            .set_credentials(USERNAME, &config.access_code)
            .set_keep_alive(Duration::from_secs(30))
            .set_max_packet_size(MAX_PACKET_SIZE, MAX_PACKET_SIZE)
            .set_transport(Transport::tls_with_config(TlsConfiguration::Rustls(
                tls::client_config(config)?,
            )));

        let (client, event_loop) = AsyncClient::new(options, 16);
        let (state_tx, state) = watch::channel(PrinterState::default());
        tokio::spawn(run_event_loop(
            event_loop,
            client.clone(),
            format!("device/{}/report", config.serial),
            state_tx,
        ));

        Ok(Self {
            client,
            request_topic: format!("device/{}/request", config.serial),
            state,
        })
    }

    /// The latest known printer state.
    pub fn state(&self) -> PrinterState {
        self.state.borrow().clone()
    }

    /// A receiver that is notified whenever the state changes.
    pub fn watch(&self) -> watch::Receiver<PrinterState> {
        self.state.clone()
    }

    /// Publishes a command on the request topic.
    ///
    /// Returns once the command is queued. The printer replies with a report,
    /// which shows up in [`Self::state`].
    pub async fn send(&self, command: Command) -> Result<()> {
        let payload = serde_json::to_vec(&command.payload())?;
        self.client
            .publish(&self.request_topic, QoS::AtMostOnce, false, payload)
            .await?;
        Ok(())
    }
}

/// Drives the connection until every [`MqttClient`] has been dropped
/// (`state_tx.is_closed()`).
///
/// After an error, the next `event_loop.poll()` reconnects, so log the
/// error, sleep briefly and keep polling. On every `ConnAck`:
/// 1. Subscribe to `report_topic`. rumqttc uses a clean session, so
///    subscriptions don't survive a reconnect.
/// 2. Send [`Command::PushAll`] so the state starts from a full report.
///
/// Pass the `print` object of each `Publish` on `report_topic` to
/// [`PrinterState::apply`], and keep [`PrinterState::connected`] in sync with
/// the connection.
async fn run_event_loop(
    event_loop: EventLoop,
    client: AsyncClient,
    report_topic: String,
    state_tx: watch::Sender<PrinterState>,
) {
    todo!("poll the event loop, subscribe on connect, merge reports into the state")
}
