//! `mangarove --health`: asks the running server whether it answers, over the same socket or port
//! it listens on. The image has no curl, and should not need one. Docker's HEALTHCHECK uses it.
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const PATIENCE: Duration = Duration::from_secs(5);
const REQUEST: &[u8] = b"GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";

/// Exit code 0 when the server answers "ok", 1 otherwise, with the reason on stderr.
pub async fn check(listen: &str) -> i32 {
    match tokio::time::timeout(PATIENCE, ask(listen)).await {
        Ok(Ok(())) => 0,
        Ok(Err(cause)) => {
            eprintln!("unhealthy: {cause}");
            1
        }
        Err(_) => {
            eprintln!("unhealthy: no answer within {} s", PATIENCE.as_secs());
            1
        }
    }
}

async fn ask(listen: &str) -> Result<(), String> {
    let reply = match listen.strip_prefix("unix:") {
        Some(path) => exchange(tokio::net::UnixStream::connect(path).await.map_err(|e| format!("{path}: {e}"))?).await?,
        None => {
            // A server on every address is also reachable here.
            let address = listen.replace("0.0.0.0", "127.0.0.1").replace("[::]", "[::1]");
            exchange(tokio::net::TcpStream::connect(&address).await.map_err(|e| format!("{address}: {e}"))?).await?
        }
    };
    is_ok(&reply)
}

async fn exchange<S: AsyncReadExt + AsyncWriteExt + Unpin>(mut stream: S) -> Result<String, String> {
    stream.write_all(REQUEST).await.map_err(|e| e.to_string())?;
    let mut reply = Vec::new();
    stream.take(4096).read_to_end(&mut reply).await.map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&reply).into_owned())
}

fn is_ok(reply: &str) -> Result<(), String> {
    let status = reply.lines().next().unwrap_or("");
    if status.split_whitespace().nth(1) == Some("200") && reply.ends_with("ok") {
        Ok(())
    } else {
        Err(format!("answered {status:?}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_plain_ok_counts() {
        assert!(is_ok("HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nok").is_ok());
        assert!(is_ok("HTTP/1.1 503 Service Unavailable\r\n\r\nok").is_err());
        assert!(is_ok("HTTP/1.1 200 OK\r\n\r\nsomething else").is_err());
        assert!(is_ok("").is_err());
    }

    #[tokio::test]
    async fn asks_over_a_unix_socket() {
        let path = std::env::temp_dir().join(format!("mangarove-health-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let listener = tokio::net::UnixListener::bind(&path).unwrap();
        tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buffer = [0; 512];
            let _ = stream.read(&mut buffer).await;
            stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nok").await.unwrap();
        });
        assert_eq!(check(&format!("unix:{}", path.display())).await, 0);
        assert_eq!(check("unix:/nonexistent/mangarove.sock").await, 1);
        let _ = std::fs::remove_file(&path);
    }
}
