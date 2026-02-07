use std::{collections::HashMap, net::UdpSocket, sync::Mutex, time::Duration};
use crate::network::message::DiscoveryMessage;
use crate::network::peer::Peer;
use once_cell::sync::Lazy;
use std::net::SocketAddr;


const DISCOVERY_PORT: u16 = 45454;
const BROADCAST_ADDR: &str = "255.255.255.255";

// Create global peer list (safe list);
static PEES : Lazy<Mutex<HashMap<String , Peer>>> = 
               Lazy::new(|| Mutex::new(HashMap::new()));


pub fn broadcaster_discovery() -> std::io::Result<()> {
    println!("start discovery for local network");
    // let socket = UdpSocket::bind("0.0.0.0")?;
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    println!("{:?}",socket);
    socket.set_broadcast(true)?;

    let msg: &str = r#"{
        "type": "DISCOVER",
        "name": "Alkesh-PC",
        "port": 5000
      }"#;

    let target = format!("{}:{}", BROADCAST_ADDR,DISCOVERY_PORT);
    println!("this is target {:?}" ,target);
    socket.send_to(msg.as_bytes(), target)?;
    Ok(())
}


pub fn listen_for_peers() -> std::io::Result<()> {
    let socket = UdpSocket::bind(("0.0.0.0", DISCOVERY_PORT))?;
    socket.set_read_timeout(Some(Duration::from_secs(1)))?;

    let mut buf = [0; 1024];
 
    loop {
        match socket.recv_from(&mut buf) {
            Ok((len, src)) => {
                // let msg = String::from_utf8_lossy(&buf[..len]);
                // println!("Discovered from {} → {}", src, msg);
                let data = &buf[..len];
                let msg : DiscoveryMessage = serde_json::from_slice(data).unwrap();

                println!("discoverd {:?}",msg);

                let mut peers = PEES.lock().unwrap();

                peers.insert(
                    msg.id.clone(),
                    Peer {
                        id : msg.id,
                        name : msg.name,
                        addr : src,
                        last_seen : std::time::Instant::now()
                    }
                );


            }
            Err(err)
                if err.kind() == std::io::ErrorKind::WouldBlock
                    || err.kind() == std::io::ErrorKind::TimedOut =>
            {
                // no packet, continue loop
            }
            Err(err) => return Err(err)
        }
    }
}

fn send_hello(
    socket : &UdpSocket , 
    target : &SocketAddr, 
    self_id : &str
) -> std::io::Result<()>{
    let msg = DiscoveryMessage {
        r#type : "Hello".into(),
        id : self_id.to_string(),
        name : "My-Pc".into(),
        port : 5000
    };

    let data = serde_json::to_vec(&msg).unwrap();
    socket.send_to(&data, target)?;
    Ok(())
}