use std::{time::Duration};

use crate::server::Server;

pub mod http_parse;
pub mod router;
pub mod server;

#[tokio::main]
async fn main() {
    let server = Server::default();

    // 获取写锁并注册路由
    {
        let mut r = server.router.write().await;
        r.add_get("/", handle_get);
        r.add_get("/sleep", handle_sleep);
    }

    // 启动服务器（异步）
    let _ = server.start().await;
}

async fn handle_get() -> String {
    let contents = include_str!("../html/a.html");
    format!(
        "{}\r\nContent-Length: {}\r\n\r\n{}",
        "HTTP/1.1 200 OK",
        contents.len(),
        contents
    )
}

async fn handle_sleep() -> String {
    let contents = include_str!("../html/a.html");
    tokio::time::sleep(Duration::from_secs(5)).await;
    format!(
        "{}\r\nContent-Length: {}\r\n\r\n{}",
        "HTTP/1.1 200 OK",
        contents.len(),
        contents
    )
}
