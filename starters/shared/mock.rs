use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

#[derive(Debug, Clone)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub headers: HashMap<String, String>,
    pub body: String,
}

pub struct MockServer {
    pub url: String,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl MockServer {
    pub async fn start(handler: impl Fn(&Request) -> (u16, String) + Send + Sync + 'static) -> Self {
        Self::start_with_delay(Duration::ZERO, handler).await
    }

    pub async fn start_with_delay(
        delay: Duration,
        handler: impl Fn(&Request) -> (u16, String) + Send + Sync + 'static,
    ) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let book = requests.clone();
        let handler = Arc::new(handler);
        tokio::spawn(async move {
            while let Ok((mut guest, _)) = listener.accept().await {
                let (handler, book) = (handler.clone(), book.clone());
                tokio::spawn(async move {
                    let Some(request) = read(&mut guest).await else { return };
                    let (status, reply) = handler(&request);
                    book.lock().unwrap().push(request);
                    tokio::time::sleep(delay).await;
                    write(&mut guest, status, &reply).await;
                });
            }
        });
        MockServer { url, requests }
    }

    pub fn requests(&self) -> Vec<Request> {
        self.requests.lock().unwrap().clone()
    }
}

async fn read(guest: &mut TcpStream) -> Option<Request> {
    let mut letter = Vec::new();
    let end = loop {
        if let Some(end) = letter.windows(4).position(|w| w == b"\r\n\r\n") {
            break end;
        }
        if guest.read_buf(&mut letter).await.ok()? == 0 {
            return None;
        }
    };
    let head = String::from_utf8_lossy(&letter[..end]).into_owned();
    let mut lines = head.lines();
    let mut first = lines.next()?.split(' ');
    let (method, path) = (first.next()?.to_string(), first.next()?.to_string());
    let headers: HashMap<String, String> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_lowercase(), value.trim().to_string()))
        .collect();
    let length: usize = headers.get("content-length").and_then(|v| v.parse().ok()).unwrap_or(0);
    let whole = end + 4 + length;
    while letter.len() < whole && guest.read_buf(&mut letter).await.ok()? > 0 {}
    let body = String::from_utf8_lossy(&letter[end + 4..]).into_owned();
    Some(Request { method, path, headers, body })
}

async fn write(guest: &mut TcpStream, status: u16, reply: &str) {
    let length = reply.len();
    let head = format!("HTTP/1.1 {status} OK\r\ncontent-type: application/json\r\ncontent-length: {length}");
    let _ = guest.write_all(format!("{head}\r\nconnection: close\r\n\r\n{reply}").as_bytes()).await;
    let _ = guest.shutdown().await;
}
