mod config;
pub fn default_config(port: u16) -> config::Config {
    config::Config { host: format!("localhost:{}", port + 1), port, retries: 3, verbose: false }
}
