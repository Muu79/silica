mod types;
use types::GpuSample;

use std::{io::Error, process::Stdio};

use tokio::{
    self,
    io::{AsyncBufReadExt, BufReader},
    process::{Child, ChildStdout, Command},
};

#[tokio::main]
async fn main() -> Result<(), Error> {
}

async fn handle_stream()

async fn get_stream() -> Result<(Child, ChildStdout), Error> {
    let mut child = Command::new("intel_gpu_top")
        .args(&["-J", "-s", "500"])
        .stdout(Stdio::piped())
        .spawn()?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| Error::new(std::io::ErrorKind::Other, "Failed to capture stdout"))?;
    Ok((child, stdout))
}
