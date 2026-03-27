mod types;
mod gpu_stream;
mod metric_server;

use types::Metrics;

use gpu_stream::handle_intel_stream;

use metric_server::handle_metric_server;

use std::{io::Error, sync::Arc};

use tokio::{
    self, try_join,
};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let metrics = Arc::new(Metrics::new()
    .map_err(|err| Error::new(std::io::ErrorKind::Other, err.to_string()))?);

    try_join!(
        handle_intel_stream(metrics.clone()),
        handle_metric_server(metrics.clone())
    )?;

    Ok(())
}


