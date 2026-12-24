use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;

fn app() -> Router {
    Router::new().route("/", get(|| async { "The harbor is open" }))
}

async fn run(listener: TcpListener, stop: impl Future<Output = ()> + Send + 'static) -> std::io::Result<()> {
    todo!()
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    println!("Open http://{} in your browser. Ctrl+C closes the harbor.", listener.local_addr()?);
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    run(listener, ctrl_c).await
}
