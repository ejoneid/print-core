use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// What the client knows about the printer, built up from its reports.
#[derive(Debug, Clone, Default)]
pub struct PrinterState {
    /// Whether the MQTT connection is up.
    pub connected: bool,
    /// The `print` objects of every report received so far, merged.
    pub report: Map<String, Value>,
}

impl PrinterState {
    /// Merges the `print` object of a report into [`Self::report`].
    ///
    /// The printer sends a full report in reply to `pushall` and, at least on
    /// the P1 and A1 series, only the changed fields after that. Nested
    /// objects such as `ams` can be partial too, so merge objects recursively
    /// instead of replacing them.
    pub(crate) fn apply(&mut self, print: Map<String, Value>) {
        todo!("merge the partial report into self.report")
    }

    /// The fields print-core uses, read from [`Self::report`].
    pub fn status(&self) -> serde_json::Result<PrinterStatus> {
        serde_json::from_value(Value::Object(self.report.clone()))
    }
}

/// Typed view of the `print` report.
///
/// Every field is optional because models and firmware versions differ in
/// what they send, and one missing field shouldn't make the whole status
/// unreadable. Add fields as needed; the raw report is in
/// [`PrinterState::report`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PrinterStatus {
    /// e.g. `IDLE`, `RUNNING`, `PAUSE`, `FINISH` or `FAILED`.
    pub gcode_state: Option<String>,
    pub bed_temper: Option<f64>,
    pub bed_target_temper: Option<f64>,
    pub nozzle_temper: Option<f64>,
    pub nozzle_target_temper: Option<f64>,
    /// As sent by the printer, e.g. `"-59dBm"`.
    pub wifi_signal: Option<String>,
    /// Progress of the current print in percent.
    pub mc_percent: Option<u8>,
    /// Estimated time left, in minutes.
    pub mc_remaining_time: Option<u32>,
    pub layer_num: Option<u32>,
    pub total_layer_num: Option<u32>,
    pub gcode_file: Option<String>,
    pub subtask_name: Option<String>,
    pub print_error: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn status_reads_partial_report() {
        let Value::Object(report) = json!({
            "bed_temper": 17.40625,
            "bed_target_temper": 0,
            "wifi_signal": "-59dBm",
            "command": "push_status",
        }) else {
            unreachable!()
        };
        let state = PrinterState {
            connected: true,
            report,
        };

        assert_eq!(
            state.status().unwrap(),
            PrinterStatus {
                bed_temper: Some(17.40625),
                bed_target_temper: Some(0.0),
                wifi_signal: Some("-59dBm".into()),
                ..Default::default()
            }
        );
    }
}
