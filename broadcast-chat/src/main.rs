use futures_util::{SinkExt, StreamExt};
use std::env;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;
use tokio_tungstenite::{accept_async, connect_async, tungstenite::Message};

const WS_ADDR: &str = "127.0.0.1:8080";
const WS_URL: &str = "ws://127.0.0.1:8080";

#[tokio::main]
async fn main() {
    let mode = env::args().nth(1).unwrap_or_default();
    match mode.as_str() {
        "server" => run_server().await,
        "client" => run_client().await,
        _ => {
            println!("Usage:");
            println!("  cargo run -- server");
            println!("  cargo run -- client");
        }
    }
}

async fn run_server() {
    let listener = TcpListener::bind(WS_ADDR)
        .await
        .expect("cannot bind websocket server");
    let (tx, _) = broadcast::channel::<String>(100);
    println!("Matthew's Computer server listening on ws://{WS_ADDR}");

    loop {
        let (stream, _) = listener.accept().await.expect("accept failed");
        let tx_clone = tx.clone();
        let rx = tx.subscribe();
        tokio::spawn(async move {
            handle_connection(stream, tx_clone, rx).await;
        });
    }
}

async fn handle_connection(
    stream: TcpStream,
    tx: broadcast::Sender<String>,
    mut rx: broadcast::Receiver<String>,
) {
    let peer_addr = stream
        .peer_addr()
        .map(|addr| addr.to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    let ws_stream = accept_async(stream)
        .await
        .expect("websocket handshake failed");
    let (mut ws_sender, mut ws_receiver) = ws_stream.split();

    let mut send_task = tokio::spawn(async move {
        while let Ok(message) = rx.recv().await {
            if ws_sender.send(Message::Text(message)).await.is_err() {
                break;
            }
        }
    });

    let tx_recv = tx.clone();
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(message)) = ws_receiver.next().await {
            if let Message::Text(text) = message {
                let formatted = format!("From {peer_addr}: {text}");
                let _ = tx_recv.send(formatted);
            }
        }
    });

    tokio::select! {
        _ = (&mut send_task) => recv_task.abort(),
        _ = (&mut recv_task) => send_task.abort(),
    }
}

async fn run_client() {
    let (ws_stream, _) = connect_async(WS_URL)
        .await
        .expect("cannot connect to websocket server");
    println!("Connected to {WS_URL}");
    let (mut ws_sender, mut ws_receiver) = ws_stream.split();

    let mut write_task = tokio::spawn(async move {
        let mut lines = BufReader::new(tokio::io::stdin()).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if ws_sender.send(Message::Text(line)).await.is_err() {
                break;
            }
        }
    });

    let mut read_task = tokio::spawn(async move {
        while let Some(Ok(message)) = ws_receiver.next().await {
            if let Message::Text(text) = message {
                println!("{text}");
            }
        }
    });

    tokio::select! {
        _ = (&mut write_task) => read_task.abort(),
        _ = (&mut read_task) => write_task.abort(),
    }
}
