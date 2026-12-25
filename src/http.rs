use futures::future::BoxFuture;
use futures::AsyncReadExt as _;

use gpui_kit::http_client::{AsyncBody, HttpClient, Request, Response, Url, http::HeaderValue};

/// reqwest client for `img()`: the same client and UA the backend uses, without a cache layer.
/// The request runs on the crate's tokio runtime because reqwest needs a reactor.
pub struct Http;

impl HttpClient for Http {
    fn user_agent(&self) -> Option<&HeaderValue> {
        None
    }

    fn proxy(&self) -> Option<&Url> {
        None
    }

    fn send(&self, req: Request<AsyncBody>) -> BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
        Box::pin(async move {
            let (head, mut body) = req.into_parts();
            let mut bytes = Vec::new();
            body.read_to_end(&mut bytes).await?;
            let (status, headers, data) = crate::rt::spawn(async move {
                let method = reqwest::Method::from_bytes(head.method.as_str().as_bytes())?;
                let mut rb = crate::catalog::HTTP
                    .request(method, head.uri.to_string())
                    .header("User-Agent", crate::catalog::UA);
                for (k, v) in head.headers.iter() {
                    if !k.as_str().eq_ignore_ascii_case("host") {
                        rb = rb.header(k.as_str(), v.as_bytes());
                    }
                }
                if !bytes.is_empty() {
                    rb = rb.body(bytes);
                }
                let resp = rb.send().await?;
                let status = resp.status();
                let headers = resp.headers().clone();
                let data = resp.bytes().await?.to_vec();
                anyhow::Ok((status, headers, data))
            })
            .await
            .map_err(|e| anyhow::anyhow!(e))??;
            let mut out = Response::builder().status(status);
            *out.headers_mut().unwrap() = headers;
            Ok(out.body(AsyncBody::from_reader(futures::io::Cursor::new(data)))?)
        })
    }
}
