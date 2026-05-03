use chrono::Utc;
use std::net::IpAddr;
use tracing::{Level, info};

fn main() {
    // Initialize the tracing subscriber with JSON formatting
    tracing_subscriber::fmt()
        .json()
        .with_max_level(Level::INFO)
        .init();

    // log::info!(
    //     "user {} (ID: {}) logged in from {} at {}",
    //     username, user_id, ip_address, timestamp
    // );

    log_user_login("alice", 42, "192.168.1.100".parse().unwrap());
    log_user_login("bob", 123, "10.0.0.50".parse().unwrap());
    log_user_login("charlie", 42, "172.16.0.1".parse().unwrap());

    #[derive(Debug)]
    struct Config {
        timeout: usize,
        retries: usize,
    }

    let error = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
    let config = Config {
        timeout: 30,
        retries: 3,
    };

    tracing::error!(
        error = ?error,
        config = ?config,
        "operation failed"
    );

    let path = std::path::PathBuf::from("/home/user/file.txt");

    // tracing::info!(
    //     display = %path, // output: "/home/user/file.txt"
    //     debug = ?path,   // output: PathBuf("/home/user/file.txt")
    //     "file path example"
    // );
}

fn log_user_login(username: &str, user_id: u64, ip_address: IpAddr) {
    let timestamp = Utc::now();

    info!(
        user_name = username,
            user_id = user_id,
            ip_address = %ip_address, // % = Display trait
            timestamp = %timestamp,
            "User login"
    );

    //     tracing:info!(
    //     string_field = "hello",
    //         number_field = 42,
    //         bool_field = true,
    //         float_field = 3.14,
    //         "even with something else..."
    // );
}
