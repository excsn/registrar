#![allow(dead_code)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub struct Request {
  pub method: String,
  pub path: String,
  pub headers: Vec<(String, String)>,
  pub body: String,
}

impl Request {
  pub fn header(&self, name: &str) -> Option<&str> {
    self
      .headers
      .iter()
      .find(|(key, _)| key.eq_ignore_ascii_case(name))
      .map(|(_, value)| value.as_str())
  }

  pub fn json(&self) -> serde_json::Value {
    serde_json::from_str(&self.body).unwrap_or_else(|e| panic!("request body is not JSON ({e}): {:?}", self.body))
  }
}

/// An HTTP/1.1 server on a free loopback port that gives the canned responses in order, one per connection.
pub struct FakeServer {
  pub url: String,
  requests: Arc<Mutex<Vec<Request>>>,
}

impl FakeServer {
  pub fn start(responses: &[(u16, &str)]) -> Self {
    let responses: Vec<_> = responses.iter().map(|(status, body)| (*status, "", *body)).collect();
    Self::start_with_headers(&responses)
  }

  /// The second item of each response holds extra header lines, each ending in `\r\n`.
  pub fn start_with_headers(responses: &[(u16, &str, &str)]) -> Self {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = requests.clone();
    let responses: Vec<(u16, String, String)> = responses.iter().map(|(s, h, b)| (*s, h.to_string(), b.to_string())).collect();

    std::thread::spawn(move || {
      for (status, extra, body) in responses {
        let (mut stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let mut parts = line.split_whitespace();
        let method = parts.next().unwrap().to_string();
        let path = parts.next().unwrap().to_string();

        let mut headers = Vec::new();
        loop {
          let mut header = String::new();
          reader.read_line(&mut header).unwrap();
          let header = header.trim_end();
          if header.is_empty() {
            break;
          }
          let (name, value) = header.split_once(':').unwrap();
          headers.push((name.to_string(), value.trim().to_string()));
        }
        let length = headers
          .iter()
          .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
          .map_or(0, |(_, value)| value.parse().unwrap());
        let mut bytes = vec![0; length];
        reader.read_exact(&mut bytes).unwrap();
        seen.lock().unwrap().push(Request {
          method,
          path,
          headers,
          body: String::from_utf8(bytes).unwrap(),
        });

        let head = if status == 204 {
          "HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n".to_string()
        } else {
          format!(
            "HTTP/1.1 {status} Canned\r\n{extra}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
          )
        };
        stream.write_all(head.as_bytes()).unwrap();
        stream.write_all(body.as_bytes()).unwrap();
      }
    });
    Self { url, requests }
  }

  pub fn requests(&self) -> Vec<Request> {
    self.requests.lock().unwrap().clone()
  }
}
