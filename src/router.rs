use std::collections::HashMap;
use std::sync::Arc;
use futures::future::BoxFuture;
use futures::FutureExt;

use anyhow::Error;

#[derive(Default)]
pub struct Router{
    map: HashMap<String, Arc<dyn Fn() -> BoxFuture<'static, String> + Send + Sync + 'static>>,
    http_version:String,
}

pub fn not_found() -> BoxFuture<'static, String>{
    async move { "404 Not Found".to_string() }.boxed()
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
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = String> + Send + 'static,
    {
        let key=format!("GET {} {}", uri, self.http_version);
        let handler: Arc<dyn Fn() -> BoxFuture<'static, String> + Send + Sync> = Arc::new(move || func().boxed());
        self.map.insert(key, handler);
    }

    pub fn add_post<F, Fut>(&mut self, uri: &str, func: F)
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = String> + Send + 'static,
    {
        let key=format!("POST {} {}", uri, self.http_version);
        let handler: Arc<dyn Fn() -> BoxFuture<'static, String> + Send + Sync> = Arc::new(move || func().boxed());
        self.map.insert(key, handler);
    }

    // 返回 Arc 克隆，避免引用临时值或悬空引用
    pub fn get(&self, uri: &str) -> Result<Arc<dyn Fn() -> BoxFuture<'static, String> + Send + Sync + 'static>, Error> {
        if let Some(h) = self.map.get(uri) {
            Ok(h.clone())
        } else {
            Ok(Arc::new(|| not_found()))
        }
    }
}