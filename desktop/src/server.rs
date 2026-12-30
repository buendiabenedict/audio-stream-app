use std::net::SocketAddr;
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

pub struct AudioServer {
    port: u16,
    token: String,
}

impl AudioServer {
    pub fn new(port: u16, token: String) -> Self {
        Self { port, token }
    }

    pub async fn run(&self, mut audio_rx: mpsc::Receiver<Vec<u8>>) {
        let addr = SocketAddr::from(([0, 0, 0, 0], self.port));
        let listener = TcpListener::bind(addr).await.expect("Failed to bind TCP port");
        println!("Audio server listening on {}", addr);

        // Accept one client at a time
        loop {
            match listener.accept().await {
                Ok((stream, peer)) => {
                    println!("Client connected: {}", peer);
                    let token = self.token.clone();
                    let rx = &mut audio_rx;
                    // We need to move ownership; use a channel clone approach
                    handle_client(stream, token, rx).await;
                }
                Err(e) => {
                    eprintln!("Accept error: {}", e);
                }
            }
        }
    }
}

async fn handle_client(
    mut stream: TcpStream,
    token: String,
    audio_rx: &mut mpsc::Receiver<Vec<u8>>,
) {
    // Disable Nagle for low latency
    let _ = stream.set_nodelay(true);

    // Read auth token from client (first 36 bytes = UUID)
    let mut auth_buf = [0u8; 36];
    if stream.read_exact(&mut auth_buf).await.is_err() {
        eprintln!("Auth read failed");
        return;
    }
    let client_token = String::from_utf8_lossy(&auth_buf);
    if client_token.trim() != token {
        eprintln!("Auth token mismatch");
        let _ = stream.write_all(b"AUTH_FAIL").await;
        return;
    }
    let _ = stream.write_all(b"AUTH_OK").await;

    // Stream audio chunks: 4-byte length prefix + payload
    while let Some(chunk) = audio_rx.recv().await {
        let len = chunk.len() as u32;
        if stream.write_all(&len.to_le_bytes()).await.is_err() {
            break;
        }
        if stream.write_all(&chunk).await.is_err() {
            break;
        }
        let _ = stream.flush().await;
    }
}

use tokio::io::AsyncReadExt;
