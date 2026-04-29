use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tokio_util::bytes::BytesMut;
use tokio_util::codec::{Framed, LengthDelimitedCodec};
use tracing::info;
use std::sync::Arc;
use tokio::sync::{RwLock, mpsc};
use tokio::{
    net::{TcpListener, TcpStream},
};


use anyhow::{Error, anyhow};

use crate::{http_parse::http::Http, router::Router};

#[derive(Serialize, Deserialize)]
pub struct Server {
    ip: String,
    port: usize,

    #[serde(skip)]
    pub router: Arc<RwLock<Router>>,
}

impl Default for Server {
    fn default() -> Self {
        Self {
            ip: "127.0.0.1".to_string(),
            port: 8080,
            router: Arc::new(RwLock::new(Router::new())),
        }
    }
}

impl Server {
    pub fn from_json(json: &String) -> Result<Self, Error> {
        let mut res: Server = serde_json::from_str(json)?;
        res.router = Arc::new(RwLock::new(Router::new()));
        Ok(res)
    }

    /*pub fn new() -> Result<Self, Error> {
        Ok(Self {
            ip: "127.0.0.1".to_string(),
            port: 0,
            router: Arc::new(RwLock::new(Router::new())),
        })
    }*/

    pub async fn start(&self) -> Result<(), Error> {
        let addr = format!("{}:{}", self.ip, self.port);
        let listener = match TcpListener::bind(addr).await {
            Ok(x) => x,
            Err(e) => {
                println!("{}", e);
                return Err(anyhow!("{}", e));
            }
        };

        loop {
            let (stream, _) = listener.accept().await?;
            info!("Connection established!");
            
            let router = Arc::clone(&self.router);
            tokio::spawn(Self::handle_connection(stream, router));
        }
    }

    async fn handle_connection(stream: TcpStream, router: Arc<RwLock<Router>>) {
        let (read, write)=stream.into_split();
        let (tx, mut rx)=mpsc::unbounded_channel();

        tokio::spawn(async move{
            let mut framed=Framed::new(write, LengthDelimitedCodec::new());
            while let Some(data)=rx.recv().await{
                framed.send(data).await.unwrap();
            }
        });

        tokio::spawn(async move{
            let mut framed=Framed::new(read, LengthDelimitedCodec::new());
            while let Some(Ok(msg))=framed.next().await{
                let tx=tx.clone();
                let value = router.clone();
                tokio::spawn(async move{
                    let resp=Self::process(&msg, value.clone()).await;
                    let _ =tx.send(resp.into());
                });
            }
        });
    }

    async fn process(msg: &BytesMut, router_ptr:Arc<RwLock<Router>>)->String{
        let router=router_ptr.blocking_read();
        let str=String::from_utf8_lossy(msg);
        let http=str.parse::<Http>().unwrap();

        let func=router.get(&http.get_require_line()).unwrap();
        func().await
    }
}
