use std::{io::Error, sync::Arc};

use crate::types::Metrics;

use axum::{Router, extract::State, routing::get};

pub async fn handle_metric_server(metrics: Arc<Metrics>) -> Result<(), Error> {
    let app = Router::new()
        .route("/metrics", get(metrics_handler))
        .with_state(Arc::clone(&metrics));

    server_loop(app).await?;

    Ok(())
}

async fn server_loop(app: Router<()>) -> Result<(), Error> {
    let listener = tokio::net::TcpListener::
        bind("0.0.0.0:9111")
        .await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn metrics_handler(State(metrics): State<Arc<Metrics>>) -> String {
    let mut text_buffer = String::new();
    let encoder = prometheus::TextEncoder::new();
    let encode_res = encoder.encode_utf8(&metrics.registry.gather(), &mut text_buffer);
    if let Err(err) = encode_res {
        eprintln!("Error encoding metrics: {}", err);
        return format!("# Error encoding metrics: {}", err);
    }
    text_buffer
}
