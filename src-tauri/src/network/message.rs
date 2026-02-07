use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct DiscoveryMessage {
    pub r#type : String,
    pub id : String,
    pub name : String,
    pub port : u16
}