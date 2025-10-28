use init_tracing_opentelemetry::TracingConfig;
use tokio_blocked::TokioBlockedLayer;
use tracing::info;
use tracing::metadata::LevelFilter;
use tracing_subscriber::layer::SubscriberExt;

#[tokio::main]
async fn main() {
    let blocked = TokioBlockedLayer::new()
        .with_warn_busy_single_poll(Some(std::time::Duration::from_micros(150)));

    let _guard = TracingConfig::default()
        .init_subscriber_ext(|subscriber| subscriber.with(blocked))
        .unwrap();

    info!("will block in 2 secs");
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

    tokio::task::spawn(async {
        // BAD!
        // This produces a warning log message.
        info!("blocking!");
        std::thread::sleep(std::time::Duration::from_secs(2));
    })
    .await
    .unwrap();

    tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
}
