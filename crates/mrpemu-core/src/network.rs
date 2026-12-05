//! Offline network simulation.
//!
//! The platform exposes a small connection-oriented API (`mr_initNetwork`,
//! `mr_getHostByName`, `mr_socket`, `mr_connect`, `mr_recv`, `mr_send`, …)
//! that applications use for downloads, login gates, and lobby traffic. The
//! original servers are retired, so this module answers the API locally:
//! host names resolve to loopback-style addresses, connections succeed, and
//! outgoing HTTP requests are answered from a local rule table instead of a
//! socket.
//!
//! Nothing here touches the host network. Requests and responses stay inside
//! the emulator, which keeps replays deterministic and lets the tests drive
//! the full request/response path.

/// Address every host name resolves to in offline mode (10.0.0.1).
pub const OFFLINE_ADDRESS: u32 = 0x0A00_0001;
/// The CMWAP gateway address applications dial directly (10.0.0.172).
pub const CMWAP_PROXY_ADDRESS: u32 = 0x0A00_00AC;
/// Maximum simultaneous sockets, matching the reference runtime.
const MAX_SOCKETS: usize = 5;
/// Bound on accumulated request bytes per socket.
const MAX_REQUEST: usize = 64 * 1024;

/// One simulated socket.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimSocket {
    pub kind: u32,
    pub protocol: u32,
    pub connected: bool,
    pub peer_ip: u32,
    pub peer_port: u16,
    /// Bytes the guest sent and the simulator has not answered yet.
    request: Vec<u8>,
    /// Response bytes waiting for `recv`.
    response: Vec<u8>,
    response_offset: usize,
    pub failed: bool,
    pub closed: bool,
}

/// The simulated network: initialization state, DNS, and sockets.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NetworkState {
    pub initialized: bool,
    pub mode: String,
    sockets: Vec<SimSocket>,
}

impl NetworkState {
    pub fn init(&mut self, mode: &str) {
        self.initialized = true;
        self.mode = mode.to_string();
    }

    pub fn close_all(&mut self) {
        self.initialized = false;
        for socket in &mut self.sockets {
            socket.closed = true;
        }
        self.sockets.clear();
    }

    /// Resolves a host name. Offline mode resolves every name to
    /// [`OFFLINE_ADDRESS`]; callers log the name for rule generation.
    pub fn resolve(&self, _name: &str) -> u32 {
        OFFLINE_ADDRESS
    }

    /// Creates a socket and returns its 1-based handle.
    pub fn open(&mut self, kind: u32, protocol: u32) -> Option<u32> {
        if self.sockets.len() >= MAX_SOCKETS {
            return None;
        }
        self.sockets.push(SimSocket {
            kind,
            protocol,
            ..SimSocket::default()
        });
        Some(self.sockets.len() as u32)
    }

    /// Marks the socket connected. Offline connections never fail.
    pub fn connect(&mut self, handle: u32, ip: u32, port: u16) -> bool {
        let Some(socket) = self.socket_mut(handle) else {
            return false;
        };
        socket.connected = true;
        socket.peer_ip = ip;
        socket.peer_port = port;
        true
    }

    /// Socket state for the `mr_plat(MR_CONNECT)` poll: `MR_SUCCESS` once
    /// connected, `MR_FAILED` for invalid/closed/errored sockets.
    pub fn state(&self, handle: u32) -> Option<i32> {
        let index = handle.checked_sub(1)? as usize;
        let socket = self.sockets.get(index)?;
        if socket.closed || socket.failed {
            return Some(-1);
        }
        Some(if socket.connected { 0 } else { 2 })
    }

    pub fn close(&mut self, handle: u32) -> bool {
        let Some(socket) = self.socket_mut(handle) else {
            return false;
        };
        if socket.closed {
            return false;
        }
        socket.closed = true;
        true
    }

    /// Records guest upload bytes. A complete HTTP request is answered into
    /// the socket's response queue; `package` is the running application's
    /// bytes, used by the download endpoints.
    pub fn send(&mut self, handle: u32, bytes: &[u8], package: &[u8]) -> Option<usize> {
        let socket = self.socket_mut(handle)?;
        if socket.failed || socket.closed {
            return None;
        }
        if (!socket.request.is_empty() || socket.kind == 0)
            && socket.request.len() + bytes.len() <= MAX_REQUEST
        {
            socket.request.extend_from_slice(bytes);
            if let Some(response) = answer_http(&socket.request, socket.peer_port, package) {
                socket.request.clear();
                socket.response = response;
                socket.response_offset = 0;
            }
        }
        Some(bytes.len())
    }

    /// Pops up to `max` response bytes. `None` means "nothing yet" and maps
    /// to a zero return from `mr_recv`.
    pub fn recv(&mut self, handle: u32, max: usize) -> Option<Vec<u8>> {
        let socket = self.socket_mut(handle)?;
        if socket.failed {
            return None;
        }
        let start = socket.response_offset;
        let end = (start + max).min(socket.response.len());
        if start >= end {
            return None;
        }
        socket.response_offset = end;
        Some(socket.response[start..end].to_vec())
    }

    fn socket_mut(&mut self, handle: u32) -> Option<&mut SimSocket> {
        self.sockets.get_mut(handle.checked_sub(1)? as usize)
    }
}

/// A parsed HTTP request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: String,
    pub host: String,
    pub path: String,
    pub port: u16,
    pub body: Vec<u8>,
}

/// Parses one complete HTTP/1.0 or HTTP/1.1 request from the accumulated
/// bytes. Returns `None` until the request is complete.
pub fn parse_http(request: &[u8], peer_port: u16) -> Option<HttpRequest> {
    let header_end = request
        .windows(4)
        .position(|window| window == b"\r\n\r\n")?;
    let header = std::str::from_utf8(&request[..header_end]).ok()?;
    let mut lines = header.split("\r\n");
    let request_line = lines.next()?;
    let mut parts = request_line.split(' ');
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();
    let version = parts.next()?;
    if !version.starts_with("HTTP/1.") {
        return None;
    }
    let mut host = None;
    let mut content_length = 0usize;
    for line in lines {
        let (name, value) = line.split_once(':')?;
        let value = value.trim();
        if name.eq_ignore_ascii_case("host") {
            host = Some(value.to_string());
        } else if name.eq_ignore_ascii_case("content-length") {
            content_length = value.parse().ok()?;
        }
    }
    let body_start = header_end + 4;
    if request.len() < body_start + content_length {
        return None;
    }
    let body = request[body_start..body_start + content_length].to_vec();
    // Proxy requests carry the absolute URL; direct requests carry a path and
    // name the target in the Host header.
    let (host, path) = if let Some(rest) = target
        .strip_prefix("http://")
        .or_else(|| target.strip_prefix("HTTP://"))
    {
        let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
        (authority.to_string(), format!("/{path}"))
    } else {
        (host.unwrap_or_default(), target)
    };
    let (host, port) = match host.split_once(':') {
        Some((host, port)) => (host.to_string(), port.parse().unwrap_or(peer_port)),
        None => (host, peer_port),
    };
    Some(HttpRequest {
        method,
        host: host.to_ascii_lowercase(),
        path,
        port,
        body,
    })
}

/// Builds a complete HTTP/1.0 response.
pub fn http_response(status: u16, body: &[u8], content_type: &str) -> Vec<u8> {
    let reason = match status {
        200 => "OK",
        404 => "Not Found",
        _ => "OK",
    };
    let mut response = format!(
        "HTTP/1.0 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    response.extend_from_slice(body);
    response
}

/// Builds a big-endian TLV record (`type`, `length`, value) used by the
/// platform's download and payment protocols.
fn tlv(tag: u32, value: &[u8]) -> Vec<u8> {
    let mut record = Vec::with_capacity(8 + value.len());
    record.extend_from_slice(&tag.to_be_bytes());
    record.extend_from_slice(&(value.len() as u32).to_be_bytes());
    record.extend_from_slice(value);
    record
}

/// Reads a 4-byte big-endian field from a TLV body.
fn field32(request: &HttpRequest, tag: u32) -> Option<u32> {
    let mut pos = 0usize;
    while pos + 8 <= request.body.len() {
        let record_tag = u32::from_be_bytes(request.body[pos..pos + 4].try_into().ok()?);
        let length = u32::from_be_bytes(request.body[pos + 4..pos + 8].try_into().ok()?) as usize;
        let value_start = pos + 8;
        let value_end = value_start.checked_add(length)?;
        if value_end > request.body.len() {
            return None;
        }
        if record_tag == tag && length == 4 {
            return Some(u32::from_be_bytes(
                request.body[value_start..value_end].try_into().ok()?,
            ));
        }
        pos = value_end;
    }
    None
}

/// Builds the `simpleDownload` reply envelope: status, product echo, a
/// transaction string, metadata (package app id, size, MD5), and the file.
fn simple_download(package: &[u8], appid: u32, product: u32) -> Vec<u8> {
    let mut metadata = Vec::new();
    metadata.extend(tlv(0x2c7, &1u32.to_be_bytes()));
    metadata.extend(tlv(0x2be, &appid.to_be_bytes()));
    metadata.extend(tlv(0x2bf, &0u32.to_be_bytes()));
    metadata.extend(tlv(0x2c0, &[]));
    metadata.extend(tlv(0x2c1, &[]));
    metadata.extend(tlv(0x2c2, &[0, 0]));
    metadata.extend(tlv(0x2c3, &0u32.to_be_bytes()));
    metadata.extend(tlv(0x2c4, &(package.len() as u32).to_be_bytes()));
    metadata.extend(tlv(0x2c5, &crate::md5::md5(package)));
    metadata.extend(tlv(0x2c6, &0u32.to_be_bytes()));

    let mut response = Vec::new();
    response.extend(tlv(0x64, &200u32.to_be_bytes()));
    response.extend(tlv(0x65, &product.to_be_bytes()));
    response.extend(tlv(0x6d, b"00000000000000000001"));
    response.extend(tlv(0x2bc, &[0, 1]));
    response.extend(tlv(0x2bd, &metadata));
    response.extend(tlv(0x2c3, &0u32.to_be_bytes()));
    response.extend(tlv(0x2d1, package));
    response
}

/// Answers a complete HTTP request from the local rules. The running
/// package's bytes stand in for the store download so the gate can finish
/// without an external server.
fn answer_http(request: &[u8], peer_port: u16, package: &[u8]) -> Option<Vec<u8>> {
    let parsed = parse_http(request, peer_port)?;
    if parsed.host.ends_with("skymobiapp.com") && parsed.path.starts_with("/simpleDownload") {
        let appid = field32(&parsed, 0x29ce).unwrap_or(0);
        let product = field32(&parsed, 0x2775).unwrap_or(0);
        // The protocol runs over HTTP; the app parses the response headers to
        // learn the transfer length before reading the TLV envelope.
        let envelope = simple_download(package, appid, product);
        return Some(http_response(200, &envelope, "application/octet-stream"));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_every_host_to_the_offline_address() {
        let network = NetworkState::default();
        assert_eq!(network.resolve("spd.skymobiapp.com"), OFFLINE_ADDRESS);
        assert_eq!(network.resolve("anything.example"), OFFLINE_ADDRESS);
    }

    #[test]
    fn socket_lifecycle_reports_state_for_polling() {
        let mut network = NetworkState::default();
        network.init("cmnet");
        let handle = network.open(0, 0).expect("socket");
        assert_eq!(network.state(handle), Some(2), "not connected yet");
        assert!(network.connect(handle, OFFLINE_ADDRESS, 80));
        assert_eq!(network.state(handle), Some(0), "connected");
        assert!(network.close(handle));
        assert_eq!(network.state(handle), Some(-1), "closed");
        assert_eq!(network.state(9), None, "unknown handle");
    }

    #[test]
    fn connection_limit_matches_the_reference_runtime() {
        let mut network = NetworkState::default();
        for _ in 0..MAX_SOCKETS {
            assert!(network.open(0, 0).is_some());
        }
        assert!(network.open(0, 0).is_none());
    }

    fn download_request(appid: u32, product: u32) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend(tlv(0x29ce, &appid.to_be_bytes()));
        body.extend(tlv(0x2775, &product.to_be_bytes()));
        let mut request = format!(
            "POST /simpleDownload HTTP/1.1\r\nHost: spd.skymobiapp.com:6009\r\nContent-Length: {}\r\n\r\n",
            body.len()
        )
        .into_bytes();
        request.extend_from_slice(&body);
        request
    }

    #[test]
    fn download_request_is_answered_with_the_package_envelope() {
        let mut network = NetworkState::default();
        let handle = network.open(0, 0).expect("socket");
        assert!(network.connect(handle, OFFLINE_ADDRESS, 80));
        let package = b"MRPG-test-package";
        let request = download_request(0x0007_530a, 0x0d86);
        assert_eq!(network.send(handle, &request, package), Some(request.len()));

        // The guest reads the response in chunks; the first read must carry
        // the HTTP status line.
        let first = network.recv(handle, 2048).expect("response");
        assert!(first.starts_with(b"HTTP/1.0 200 OK\r\n"));
        let mut response = first;
        while let Some(chunk) = network.recv(handle, 2048) {
            response.extend_from_slice(&chunk);
        }
        let header_end = response
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .expect("headers");
        let body = &response[header_end + 4..];

        // Envelope: status 200, echoed product, metadata with app id, size
        // and MD5, then the package bytes.
        let mut pos = 0usize;
        let mut fields = Vec::new();
        while pos + 8 <= body.len() {
            let tag = u32::from_be_bytes(body[pos..pos + 4].try_into().unwrap());
            let length = u32::from_be_bytes(body[pos + 4..pos + 8].try_into().unwrap()) as usize;
            fields.push((tag, body[pos + 8..pos + 8 + length].to_vec()));
            pos += 8 + length;
        }
        assert_eq!(pos, body.len(), "envelope is fully consumed");
        let status = fields.iter().find(|(tag, _)| *tag == 0x64).unwrap();
        assert_eq!(status.1, 200u32.to_be_bytes());
        let product = fields.iter().find(|(tag, _)| *tag == 0x65).unwrap();
        assert_eq!(product.1, 0x0d86u32.to_be_bytes());
        let payload = fields.iter().find(|(tag, _)| *tag == 0x2d1).unwrap();
        assert_eq!(payload.1, package);
        let metadata = fields.iter().find(|(tag, _)| *tag == 0x2bd).unwrap();
        assert!(metadata
            .1
            .windows(16)
            .any(|window| window == crate::md5::md5(package)));
    }

    #[test]
    fn incomplete_requests_wait_for_the_body() {
        let mut network = NetworkState::default();
        let handle = network.open(0, 0).expect("socket");
        let request = download_request(1, 2);
        let (head, tail) = request.split_at(request.len() - 3);
        assert_eq!(network.send(handle, head, b"x"), Some(head.len()));
        assert!(network.recv(handle, 2048).is_none(), "no response yet");
        assert_eq!(network.send(handle, tail, b"x"), Some(tail.len()));
        assert!(
            network.recv(handle, 2048).is_some(),
            "answered once complete"
        );
    }

    #[test]
    fn proxy_absolute_urls_and_host_headers_both_parse() {
        let direct = b"POST /simpleDownload HTTP/1.1\r\nHost: spd.skymobiapp.com:6009\r\n\r\n";
        let parsed = parse_http(direct, 80).expect("direct request");
        assert_eq!(parsed.host, "spd.skymobiapp.com");
        assert_eq!(parsed.path, "/simpleDownload");

        let proxy = b"GET http://rop.skymobiapp.com/payOne?x=1 HTTP/1.0\r\nHost: rop.skymobiapp.com\r\n\r\n";
        let parsed = parse_http(proxy, 80).expect("proxy request");
        assert_eq!(parsed.host, "rop.skymobiapp.com");
        assert_eq!(parsed.path, "/payOne?x=1");
    }

    #[test]
    fn unknown_endpoints_receive_no_synthetic_response() {
        let mut network = NetworkState::default();
        let handle = network.open(0, 0).expect("socket");
        let request = b"GET /nothing HTTP/1.0\r\nHost: example.com\r\n\r\n";
        assert_eq!(network.send(handle, request, b"x"), Some(request.len()));
        assert!(network.recv(handle, 2048).is_none());
    }
}
