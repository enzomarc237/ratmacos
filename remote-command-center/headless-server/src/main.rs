use std::net::SocketAddr;
use futures_util::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::process::Command;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use std::fs::OpenOptions;
use std::io::Write;

async fn handle_connection(stream: TcpStream) {
    let ws_stream = match accept_async(stream).await {
        Ok(ws) => ws,
        Err(e) => {
            eprintln!("WebSocket handshake error: {}", e);
            return;
        }
    };

    let (mut write, mut read) = ws_stream.split();

    while let Some(msg) = read.next().await {
        match msg {
            Ok(msg) => {
                if msg.is_text() {
                    let command = msg.to_text().unwrap();
                    let mut file = OpenOptions::new().append(true).create(true).open("server.log").unwrap();
                    writeln!(file, "Received command: {}", command).unwrap();

                    let output = Command::new("sh")
                        .arg("-c")
                        .arg(command)
                        .output()
                        .await;

                    let response = match output {
                        Ok(output) => {
                            String::from_utf8_lossy(&output.stdout).to_string()
                                + &String::from_utf8_lossy(&output.stderr).to_string()
                        }
                        Err(e) => e.to_string(),
                    };

                    writeln!(file, "Sending response: {}", response).unwrap();

                    if let Err(e) = write.send(Message::Text(response)).await {
                        eprintln!("Error sending message: {}", e);
                        break;
                    }
                }
            }
            Err(e) => {
                eprintln!("WebSocket error: {}", e);
                break;
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let addr = "127.0.0.1:9001".parse::<SocketAddr>().unwrap();
    let listener = TcpListener::bind(&addr).await.expect("Failed to bind");

    println!("WebSocket server listening on: {}", addr);

    while let Ok((stream, _)) = listener.accept().await {
        tokio::spawn(handle_connection(stream));
    }
}
