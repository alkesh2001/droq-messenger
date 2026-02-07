use std::thread;
use crate::network::discovery::{broadcaster_discovery, listen_for_peers};


#[tauri::command]
pub fn start_discovery() {
    thread::spawn(|| {
        if let Err(e) = listen_for_peers() {
            eprintln!("Discovery listener error: {}", e);
        }
    });

    if let Err(e) = broadcaster_discovery() {
        eprintln!("Broadcast error: {}", e);
    }
}
