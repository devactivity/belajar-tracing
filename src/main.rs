// span: "process_payment"
//     event: "validating card"
//     event: "card validated successfully"
//     event: "charging amount"
//     event: "charge successful"

// example 1
// ---------------------------
// fn main() {
//     // initialize
//     tracing_subscriber::fmt().with_max_level(Level::INFO).init();
//
//     tracing::info!("application started");
//
//     tracing::warn!(
//         component = "database",
//         connection_pool_size = 10,
//         "connection pool nearly exhausted"
//     );
//
//     let user_count = 100;
//     tracing::error!("too many users: {user_count}");
//
//     tracing::info!(
//         user_id = 1,
//         action = "login",
//         ip_address = "192.168.1.1",
//         ""
//     );
//
//     tracing::trace!("entering function calculate_fibonacci");
//     tracing::debug!(n = 10, "entering function calculate_fibonacci");
//     tracing::info!(result = 55, "entering function calculate_fibonacci");
//     tracing::warn!("entering function calculate_fibonacci");
//     tracing::error!(error = "entering function calculate_fibonacci");
//
//     log_with_dynamic_level(Level::ERROR, "this is an error message");
// }
//
// fn log_with_dynamic_level(level: Level, message: &str) {
//     // tracing::event!();
//     match level {
//         Level::ERROR => tracing::error!("{}", message),
//         Level::WARN => tracing::warn!("{}", message),
//         Level::INFO => tracing::info!("{}", message),
//         Level::DEBUG => tracing::debug!("{}", message),
//         Level::TRACE => tracing::trace!("{}", message),
//     }
// }
//
// example 2
// ---------------------------
// #[tracing::instrument]
// fn validate_transaction(transaction_id: u64) -> bool {
//     transaction_id % 2 == 0
// }
//
// #[tracing::instrument]
// fn charge_amount(amount: f64) -> bool {
//     amount < 1000.0
// }
//
// #[tracing::instrument]
// fn proccess_transaction(transaction_id: u64, amount: f64) {
//     tracing::info!(amount = amount, "starting transaction processing");
//
//     if validate_transaction(transaction_id) {
//         tracing::info!("transaction validated");
//
//         if charge_amount(amount) {
//             tracing::info!("account charged successfully");
//         } else {
//             tracing::error!("failed to charge account");
//         }
//     } else {
//         tracing::warn!("transaction validation failed");
//     }
// }
//
// fn main() {
//     tracing_subscriber::fmt().with_max_level(Level::INFO).init();
//
//     proccess_transaction(12, 99.99);
// }
//
// #[tracing::instrument]
// fn expensive_operation() {
//     tracing::info!("performing expensive operation");
//     // do some work here..
// }

enum OperationError {
    NetworkFailure,
    Timeout,
}

fn risky_operation() -> Result<i32, OperationError> {
    Err(OperationError::Timeout)
}

impl std::fmt::Display for OperationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            OperationError::NetworkFailure => write!(f, "network failure"),
            OperationError::Timeout => write!(f, "timeout occurred"),
        }
    }
}

impl OperationError {
    fn kind(&self) -> &str {
        match *self {
            OperationError::NetworkFailure => "network failure",
            OperationError::Timeout => "timeout occurred",
        }
    }
}

fn main() {
    tracing_subscriber::fmt::init();

    match risky_operation() {
        Ok(value) => {
            tracing::info!(result = ?value, "operation succeeded");
        }
        Err(e) => {
            tracing::error!(error = %e, error_kind = ?e.kind(), "operation failed");
        }
    }
}
