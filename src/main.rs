// # events
// fn main() {
//     // initialize
//     tracing_subscriber::fmt::init();
//
//     tracing::info!("Hello, tracing world!");
//     let e = "Connection timeout";
//     tracing::error!(error = %e, "failed to connect to database");
// }

// # spans
// fn main() {
//     tracing_subscriber::fmt::init();
//
//     process_order(12345);
// }
//
// #[tracing::instrument]
// fn process_order(order_id: u64) {
//     tracing::info!("Processing order");
//
//     validate_order();
//     charge_payment();
//     ship_order();
// }
//
// fn _aprocess_order(order_id: u64) {
//     let span = tracing::info_span!("process_order", order_id = order_id);
//
//     let _guard = span.enter();
//
//     tracing::info!("Processing order");
//
//     validate_order();
//     charge_payment();
//     ship_order();
// }
//
// fn validate_order() {
//     tracing::info!("Validating order...");
// }
// fn charge_payment() {
//     tracing::info!("Charging payment..");
// }
// fn ship_order() {
//     tracing::info!("Shipping order...");
// }

// # fields
// use tracing::info;
//
// fn main() {
//     tracing_subscriber::fmt::init();
//
//     info!(
//         user = 52,
//         action = "login",
//         ip = "192.168.1.1",
//         success = true,
//         "User authentication successful"
//     );
// }

// # subscribers
// Your program -> Events/Spans -> Subscriber -> Output (stdout, file, network, etc.)
// fn main() {
//     tracing_subscriber::fmt()
//         .with_env_filter(tracing_subscriber::EnvFilter::from_env("RUST_LOG"))
//         .init();
//
//     tracing::info!(
//         user = 52,
//         action = "login",
//         ip = "192.168.1.1",
//         success = true,
//         "User authentication successful"
//     );
// }
// # layers

use std::io::Write;
use tracing::{debug, error, info, warn};
use tracing_subscriber::{EnvFilter, Layer, fmt, layer::SubscriberExt, util::SubscriberInitExt};

struct RemoteWriter;

impl Write for RemoteWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        print!("[REMOTE] {}", String::from_utf8_lossy(buf));
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn main() {
    let console_layer = fmt::layer().with_filter(EnvFilter::new("info"));

    let remote_layer = fmt::layer()
        .with_writer(|| RemoteWriter)
        .with_filter(EnvFilter::new("info"));

    tracing_subscriber::registry()
        .with(console_layer)
        .with(remote_layer)
        .init();

    let user_id = 12345;
    let username = "john";

    tracing::info!(
        user.id = user_id,
        user.name = username,
        "User logged in successfully"
    );

    debug!("This is a DEBUG log - won't appear (below INFO level)");
    info!("This is a INFO log - appear in both console and remote");
    warn!("This is a WARN log - appear in both console and remote");
    error!("This is a ERROR log - appear in both console and remote");
}
