use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::Message as WsMessage};

pub async fn chat_handler(ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(socket: WebSocket) {
    let (mut sender, mut receiver) = socket.split();

    // Connect to OpenClaw Gateway
    let url = "ws://127.0.0.1:18789/operator";
    let (ws_stream, _) = match connect_async(url).await {
        Ok(v) => v,
        Err(e) => {
            tracing::error!("Failed to connect to OpenClaw: {}", e);
            return;
        }
    };

    let (mut ws_sender, mut ws_receiver) = ws_stream.split();

    // Forward client messages to OpenClaw
    let client_to_oc = async {
        while let Some(msg) = receiver.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    if let Err(e) = ws_sender.send(WsMessage::Text(text)).await {
                        tracing::error!("Send to OpenClaw error: {}", e);
                        break;
                    }
                }
                Ok(Message::Close(_)) => break,
                Err(e) => {
                    tracing::error!("Client error: {}", e);
                    break;
                }
                _ => {}
            }
        }
    };

    // Forward OpenClaw messages to client
    let oc_to_client = async {
        while let Some(msg) = ws_receiver.next().await {
            match msg {
                Ok(WsMessage::Text(text)) => {
                    if let Err(e) = sender.send(Message::Text(text)).await {
                        tracing::error!("Send to client error: {}", e);
                        break;
                    }
                }
                Ok(WsMessage::Close(_)) => break,
                Err(e) => {
                    tracing::error!("OpenClaw error: {}", e);
                    break;
                }
                _ => {}
            }
        }
    };

    tokio::select! {
        _ = client_to_oc => {},
        _ = oc_to_client => {},
    }

    tracing::info!("WebSocket closed");
}
