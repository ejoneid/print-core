use serde_json::{Value, json};

/// A command published on `device/{serial}/request`.
#[derive(Debug, Clone)]
pub enum Command {
    /// Ask for a full status report.
    PushAll,
    Pause,
    Resume,
    Stop,
    /// Start printing a `.3mf` that is already on the printer.
    StartPrint(StartPrint),
}

/// Parameters for [`Command::StartPrint`].
#[derive(Debug, Clone)]
pub struct StartPrint {
    /// Path of the file on the printer, e.g. `/cache/model.gcode.3mf`.
    pub file: String,
    /// Plate number inside the `.3mf`, starting at 1.
    pub plate: u32,
    /// Feed filament from the AMS instead of the external spool.
    pub use_ams: bool,
}

impl Command {
    /// The JSON payload for this command.
    ///
    /// The printer echoes `sequence_id` in its reply. Every command sends
    /// `"0"` for now; use a counter if replies need to be matched to requests.
    pub(crate) fn payload(&self) -> Value {
        match self {
            Self::PushAll => json!({ "pushing": { "sequence_id": "0", "command": "pushall" } }),
            Self::Pause => print_command("pause"),
            Self::Resume => print_command("resume"),
            Self::Stop => print_command("stop"),
            // The `project_file` print command. OpenBambuAPI's mqtt.md lists
            // its fields; the file URL and required flags vary by model, so
            // check them against your printer.
            Self::StartPrint(start) => todo!("build the project_file payload"),
        }
    }
}

fn print_command(command: &str) -> Value {
    json!({ "print": { "sequence_id": "0", "command": command } })
}
