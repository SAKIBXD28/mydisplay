use windows::Win32::UI::Input::KeyboardAndMouse::*;
use std::net::SocketAddr;
use tokio::net::UdpSocket;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let socket = tokio::net::UdpSocket::bind("0.0.0.0:9999").await?;
    println!("Host started on port 9999. Waiting for Android app...");
    let mut buf = [0u8; 1024];
    let (_, client_addr) = socket.recv_from(&mut buf).await?;
    println!("Connected to Android at {}", client_addr);
    loop {
        // Capture and send logic goes here (Skeleton)
        tokio::time::sleep(std::time::Duration::from_millis(16)).await;
    }
}
