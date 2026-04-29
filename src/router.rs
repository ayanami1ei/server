use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use bytes::Bytes;

use futures::future::BoxFuture;
use futures::FutureExt;
use http_body_util::Full;
use hyper::{Request, Response};
use hyper::body::Incoming;

pub trait HandlerFn: Fn(Request<Incoming>) -> BoxFuture<'static, Response<Full<Bytes>>> + Send + Sync + 'static {}

impl<T> HandlerFn for T
where
    T: Fn(Request<Incoming>) -> BoxFuture<'static, Response<Full<Bytes>>> + Send + Sync + 'static,
{}

#[derive(Default)]
pub struct Router{
    map: HashMap<String, Arc<dyn HandlerFn>>,
    http_version:String,
}

fn not_found(_req: Request<Incoming>) -> BoxFuture<'static, Response<Full<Bytes>>> {
    async move {
        Response::builder()
            .status(404)
            .header("Content-Length", "13")
            .body(Full::new(Bytes::from("404 Not Found")))
            .unwrap()
    }
    .boxed()
}

impl Router{
    pub fn new() -> Self {
        Self { 
            map: HashMap::new(),
            http_version:"HTTP/1.1".to_string(),
        }
    }

    pub fn add_get<F, Fut>(&mut self, uri: &str, func: F)
    where
        F: Fn(Request<Incoming>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Response<Full<Bytes>>> + Send + 'static,
    {
        let key = format!("GET {} {}", uri, self.http_version);
        let wrapped = move |req: Request<Incoming>| func(req).boxed();
        self.map.insert(key, Arc::new(wrapped));
    }

    pub fn add_post<F, Fut>(&mut self, uri: &str, func: F)
    where
        F: Fn(Request<Incoming>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Response<Full<Bytes>>> + Send + 'static,
    {
        let key = format!("POST {} {}", uri, self.http_version);
        let wrapped = move |req: Request<Incoming>| func(req).boxed();
        self.map.insert(key, Arc::new(wrapped));
    }

    pub fn get(&self, uri: &str) -> Arc<dyn HandlerFn> {
        self.map.get(uri).cloned().unwrap_or_else(|| Arc::new(not_found))
    }
}