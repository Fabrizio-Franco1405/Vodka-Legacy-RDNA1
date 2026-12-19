use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
use std::time::{SystemTime, UNIX_EPOCH};

pub const DEFAULT_CLIENT_ID: &str = "1583675455150629009";

pub struct DiscordPresence {
    client: Option<DiscordIpcClient>,
    client_id: String,
    active: bool,
    start_timestamp: i64,
}

impl DiscordPresence {
    pub fn new(client_id: Option<&str>) -> Self {
        let id = client_id
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(DEFAULT_CLIENT_ID)
            .to_string();
        Self {
            client: None,
            client_id: id,
            active: false,
            start_timestamp: 0,
        }
    }

    fn ensure_connected(&mut self) -> bool {
        if self.client.is_some() {
            return true;
        }
        let Ok(mut client) = DiscordIpcClient::new(&self.client_id) else {
            return false;
        };
        if client.connect().is_ok() {
            self.client = Some(client);
            true
        } else {
            false
        }
    }

    pub fn sync(&mut self, game_running: bool, details: &str, state: &str) {
        if game_running {
            if self.active {
                return;
            }
            if !self.active {
                self.start_timestamp = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
            }
            if !self.ensure_connected() {
                return;
            }
            if let Some(client) = &mut self.client {
                let assets = activity::Assets::new()
                    .large_image("cover")
                    .large_text("Grand Theft Auto VI")
                    .small_image("icon")
                    .small_text("VODKA Linux Launcher (Proton)");

                let timestamps = activity::Timestamps::new().start(self.start_timestamp);

                let payload = activity::Activity::new()
                    .details(details)
                    .state(state)
                    .assets(assets)
                    .timestamps(timestamps);

                if client.set_activity(payload).is_ok() {
                    self.active = true;
                } else {
                    self.client = None;
                    self.active = false;
                }
            }
        } else if self.active {
            self.clear();
        }
    }

    pub fn clear(&mut self) {
        if let Some(client) = &mut self.client {
            let _ = client.clear_activity();
            let _ = client.close();
        }
        self.client = None;
        self.active = false;
    }
}

impl Drop for DiscordPresence {
    fn drop(&mut self) {
        self.clear();
    }
}
