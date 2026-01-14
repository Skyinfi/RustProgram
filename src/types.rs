use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebDACconfig {
    pub server_url: String,
    pub username: String,
    pub password: String,
    pub auto_sync: bool,
    pub remote_base_path: String,
    pub sync_interval_secs: u64,
}

impl Default for WebDACconfig {
    fn default() -> Self {
        Self {
            server_url: String:: new(),
            username: String:: new(),
            password: String:: new(),
            remot_base_path: "/".to_string(),
            auto_sync: false,
            sync_interval_secs: 300,
        }
    }
}

