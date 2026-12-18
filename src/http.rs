use reqwest::Client;
use std::time::Duration;
pub fn client() -> reqwest::Result<Client> {
    Client::builder()
        .user_agent("Alpaca-Git/0.1")
        .timeout(Duration::from_secs(20))
        .pool_max_idle_per_host(1)
        .build()
}
