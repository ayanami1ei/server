use bytes::Bytes;
use http_body_util::Full;
use hyper::{body::Incoming, Request, Response};
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use serde::{Deserialize, Serialize};
use tracing::{error, info};
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::net::{TcpListener, TcpStream};

use anyhow::{Error, anyhow};

use crate::router::Router;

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

    pub async fn start(&self) -> Result<(), Error> {
        let addr = format!("{}:{}", self.ip, self.port);
        let listener = match TcpListener::bind(addr).await {
            Ok(x) => x,
            Err(e) => {
                println!("{}", e);
                return Err(anyhow!("{}", e));
            }
        };

        info!("server started in {}:{}", self.ip, self.port);

        loop {
            let (stream, _) = match listener.accept().await{
                Ok(x)=>x,
                Err(e)=>{
                    error!(?e, "accept failed");
                    return Err(e.into());
                }
            };
            //info!("Connection established!");
            
            let router = Arc::clone(&self.router);
            tokio::spawn(Self::handle_connection(stream, router));
        }
    }

    async fn handle_connection(stream: TcpStream, router: Arc<RwLock<Router>>) {
        let io = TokioIo::new(stream);
        if let Err(e) = hyper::server::conn::http1::Builder::new()
            .serve_connection(io, service_fn(move |req| {
                let router = router.clone();
                async move {
                    Ok::<_, hyper::Error>(Self::process(req, router).await)
                }
            }))
            .await
        {
            error!(?e, "connection error");
        }
    }

    async fn process(req: Request<Incoming>, router_ptr: Arc<RwLock<Router>>) -> Response<Full<Bytes>> {
        let router = router_ptr.read().await;
        let key = format!("{} {} HTTP/1.1", req.method(), req.uri().path());
        info!("routing: {}", key);

        let handler = router.get(&key);
        handler(req).await
    }
}
