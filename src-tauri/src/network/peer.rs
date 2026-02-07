use std::net::SocketAddr;
use std::time::Instant;

pub struct Peer {
    pub id: String,
    pub name: String,
    pub addr: SocketAddr,
    pub last_seen: Instant,
}
