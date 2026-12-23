//! What both clients share for talking HTTP.

use fibre_http::{AsyncBody, AsyncClient, Response};
use std::{
  fmt::Write,
  time::{Duration, SystemTime, UNIX_EPOCH},
};

/// Long enough for the slowest documented call, Porkbun's `/hosting/create`, which can take over 30 seconds.
pub(crate) const DEFAULT_TIMEOUT: Duration = Duration::from_secs(120);

/// A client that does not follow redirects, which would send the credentials to another server.
pub(crate) fn client() -> AsyncClient {
  AsyncClient::builder()
    .redirects(0)
    .build_async()
    .expect("the client configuration is valid")
}

/// Escapes a value so that it stays one segment of a URL path.
pub(crate) fn segment(value: &str) -> String {
  if value == "." || value == ".." {
    return value.replace('.', "%2E");
  }
  let mut escaped = String::with_capacity(value.len());
  for byte in value.bytes() {
    match byte {
      b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'*' | b'@' => escaped.push(byte as char),
      _ => {
        let _ = write!(escaped, "%{byte:02X}");
      }
    }
  }
  escaped
}

/// How long a 429 asks to wait: `Retry-After` in seconds or `X-RateLimit-Reset` as a Unix time.
/// Porkbun sends the headers with other responses too.
pub(crate) fn retry_after(response: &Response<AsyncBody>) -> Option<Duration> {
  if response.status().as_u16() != 429 {
    return None;
  }
  let number = |name: &str| response.headers().get(name)?.to_str().ok()?.trim().parse::<u64>().ok();
  if let Some(seconds) = number("retry-after") {
    return Some(Duration::from_secs(seconds));
  }
  let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
  number("x-ratelimit-reset").map(|reset| Duration::from_secs(reset.saturating_sub(now)))
}
