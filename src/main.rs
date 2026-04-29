use std::{path::Path, time::Duration};
use bytes::Bytes;
use http_body_util::Full;
use hyper::{Request, Response, body::Incoming};
use std::sync::LazyLock;
use tokio::{fs::File, io::AsyncReadExt};

static INDEX_HTML: LazyLock<Bytes> = LazyLock::new(|| {
    Bytes::from(include_str!("../html/a.html"))
});
use tracing::{Level, error, info};

use crate::server::Server;

pub mod http_parse;
pub mod router;
pub mod server;

#[tokio::main]
async fn main() {
    let time_fmt = time::format_description::parse(
        "[year]-[month padding:zero]-[day padding:zero] [hour]:[minute]:[second]",
    ).unwrap();
    
    // LocalTime会存在 unknown time 的风险，可以使用 OffsetTime 替换    
    // let timer = tracing_subscriber::fmt::time::LocalTime::new(time_fmt);
    
    let time_offset = time::UtcOffset::current_local_offset().unwrap_or_else(|_| time::UtcOffset::UTC);
    let timer = tracing_subscriber::fmt::time::OffsetTime::new(time_offset, time_fmt);
    tracing_subscriber::fmt()
        .with_max_level(Level::ERROR)
        .with_timer(timer)
        .init();

    let mut file=File::open(Path::new("config/server.json")).await.unwrap();
    let mut json= Vec::new();
    match file.read_to_end(&mut json).await{
        Ok(_)=>{},
        Err(e)=>{
            error!(?e, "json read error");
            return;
        }
    };

    info!("server config: {}", String::from_utf8_lossy(&json));

    let server = match Server::from_json(&String::from_utf8_lossy(&json).to_string()){
        Ok(x)=>x,
        Err(e)=>{
            error!(?e, "josn read error");
            return;
        }
    };

    // 获取写锁并注册路由
    {
        let mut r = server.router.write().await;
        r.add_get("/", handle_get);
        r.add_get("/sleep", handle_sleep);
    }

    // 启动服务器（异步）
    let _ = server.start().await;


}

async fn handle_get(_req: Request<Incoming>) -> Response<Full<Bytes>> {
    Response::builder()
        .status(200)
        .header("Content-Length", INDEX_HTML.len())
        .body(Full::new(INDEX_HTML.clone()))
        .unwrap()
}

async fn handle_sleep(_req: Request<Incoming>) -> Response<Full<Bytes>> {
    tokio::time::sleep(Duration::from_secs(5)).await;
    Response::builder()
        .status(200)
        .header("Content-Length", INDEX_HTML.len())
        .body(Full::new(INDEX_HTML.clone()))
        .unwrap()
}
