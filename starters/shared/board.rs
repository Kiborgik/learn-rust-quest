use guildboard::api::router;
use guildboard::store::Store;
use tokio::net::TcpListener;

pub async fn open_board() -> String {
    let store = Store::open("sqlite::memory:").await.unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router(store)).await });
    url
}
