//! FTPS access to the printer's SD card.
//!
//! The printer serves implicit FTPS on port 990: TLS starts as soon as the
//! TCP connection opens, before any FTP command.

use suppaftp::tokio::AsyncRustlsFtpStream;
use tokio::io::AsyncRead;

use crate::{PrinterConfig, Result};

const PORT: u16 = 990;

/// A file or directory on the printer.
#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
}

/// FTPS client for the printer's SD card.
///
/// Opens a new connection for each call. print-core only touches files now
/// and then, and a fresh connection means never having to recover a stale one.
#[derive(Debug, Clone)]
pub struct FtpClient {
    config: PrinterConfig,
}

impl FtpClient {
    pub fn new(config: &PrinterConfig) -> Self {
        Self {
            config: config.clone(),
        }
    }

    /// Lists `dir`, e.g. `/` or `/cache`.
    ///
    /// `LIST` returns `ls -l` style lines, which
    /// `suppaftp::list::File::try_from` parses.
    pub async fn list(&self, dir: &str) -> Result<Vec<FileEntry>> {
        todo!("LIST dir and parse the lines into FileEntry")
    }

    /// Uploads `data` to `remote_path`, e.g. `/cache/model.gcode.3mf`, and
    /// returns the number of bytes written.
    ///
    /// suppaftp transfers in ASCII mode by default, which corrupts binary
    /// files: call `transfer_type(FileType::Binary)` before `put_file`.
    pub async fn upload<R>(&self, remote_path: &str, data: &mut R) -> Result<u64>
    where
        R: AsyncRead + Unpin,
    {
        todo!("switch to binary mode and put_file")
    }

    /// Opens a logged-in connection.
    ///
    /// Use `AsyncRustlsFtpStream::connect_secure_implicit` with an
    /// `AsyncRustlsConnector` made from `tls::client_config`. Its `domain`
    /// argument is the name the certificate is checked against.
    async fn connect(&self) -> Result<AsyncRustlsFtpStream> {
        todo!("connect to host:PORT with implicit TLS and log in")
    }
}
