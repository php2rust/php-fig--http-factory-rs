//! The one test binary: an in-memory PSR-7 implementation (taken from
//! psr-http-message's own tests) and a factory written against the PSR-17
//! traits, to check that each factory interface can be implemented and
//! used as PSR-17 describes. The package has no PHPUnit tests upstream.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "streams, URIs and uploaded files are shared PHP objects"
)]
#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a poisoned lock or an oversized buffer is a test bug"
)]
#![expect(
    clippy::significant_drop_tightening,
    reason = "test streams hold their lock for the whole call, as a PHP call runs to its end"
)]

use std::sync::{Arc, Mutex, MutexGuard};
use std::{env, fs, process, str};

use php2rs_compatibility_tools::value::stream::{self as php_stream, Resource};
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpString, Thrown, Value};
use php2rs_php_fig_http_factory::{
    RequestFactoryInterface, ResponseFactoryInterface, ServerRequestFactoryInterface,
    StreamFactoryInterface, UPLOAD_ERR_OK, UploadedFileFactoryInterface, UriArg,
    UriFactoryInterface,
};
use psr_http_message::{
    HeaderValue, Headers, MessageInterface, RequestInterface, ResponseInterface,
    ServerRequestInterface, Stream, StreamInterface, UploadedFile, UploadedFileInterface,
    UploadedFiles, Uri, UriInterface, Whence,
};

fn invalid(message: &str) -> Thrown {
    Thrown::new("InvalidArgumentException", message, 0)
}

fn runtime(message: &str) -> Thrown {
    Thrown::new("RuntimeException", message, 0)
}

// --- Stream ----------------------------------------------------------------

#[derive(Default)]
struct Buffer {
    bytes: Vec<u8>,
    position: usize,
    closed: bool,
}

#[derive(Default)]
struct MemoryStream(Mutex<Buffer>);

impl MemoryStream {
    fn shared(bytes: &[u8]) -> Stream {
        Arc::new(Self(Mutex::new(Buffer {
            bytes: bytes.to_vec(),
            ..Buffer::default()
        })))
    }

    fn buffer(&self) -> MutexGuard<'_, Buffer> {
        self.0.lock().unwrap()
    }
}

impl StreamInterface for MemoryStream {
    fn to_php_string(&self) -> Result<PhpString, Thrown> {
        let mut buffer = self.buffer();
        if buffer.closed {
            return Err(runtime("Stream is detached"));
        }
        buffer.position = buffer.bytes.len();
        Ok(PhpString::from(buffer.bytes.clone()))
    }

    fn close(&self) -> Result<(), Thrown> {
        self.buffer().closed = true;
        Ok(())
    }

    fn detach(&self) -> Option<Resource> {
        self.buffer().closed = true;
        None
    }

    fn get_size(&self) -> Result<Option<i64>, Thrown> {
        let buffer = self.buffer();
        Ok((!buffer.closed).then(|| i64::try_from(buffer.bytes.len()).unwrap()))
    }

    fn tell(&self) -> Result<i64, Thrown> {
        let buffer = self.buffer();
        if buffer.closed {
            return Err(runtime("Stream is detached"));
        }
        Ok(i64::try_from(buffer.position).unwrap())
    }

    fn eof(&self) -> bool {
        let buffer = self.buffer();
        buffer.closed || buffer.position >= buffer.bytes.len()
    }

    fn is_seekable(&self) -> bool {
        !self.buffer().closed
    }

    fn seek(&self, offset: i64, whence: Whence) -> Result<(), Thrown> {
        let mut buffer = self.buffer();
        let base = match whence {
            Whence::Set => 0,
            Whence::Cur => i64::try_from(buffer.position).unwrap(),
            Whence::End => i64::try_from(buffer.bytes.len()).unwrap(),
        };
        let target = usize::try_from(base + offset)
            .map_err(|_| runtime("Unable to seek to stream position"))?;
        buffer.position = target;
        Ok(())
    }

    fn is_writable(&self) -> bool {
        !self.buffer().closed
    }

    fn write(&self, string: &[u8]) -> Result<i64, Thrown> {
        let mut buffer = self.buffer();
        if buffer.closed {
            return Err(runtime("Cannot write to a non-writable stream"));
        }
        let start = buffer.position;
        let end = start + string.len();
        if buffer.bytes.len() < end {
            buffer.bytes.resize(end, 0);
        }
        buffer.bytes[start..end].copy_from_slice(string);
        buffer.position = end;
        Ok(i64::try_from(string.len()).unwrap())
    }

    fn is_readable(&self) -> bool {
        !self.buffer().closed
    }

    fn read(&self, length: i64) -> Result<PhpString, Thrown> {
        let mut buffer = self.buffer();
        if buffer.closed {
            return Err(runtime("Cannot read from non-readable stream"));
        }
        let length =
            usize::try_from(length).map_err(|_| runtime("Length parameter cannot be negative"))?;
        let start = buffer.position.min(buffer.bytes.len());
        let end = (start + length).min(buffer.bytes.len());
        buffer.position = end;
        Ok(PhpString::from(&buffer.bytes[start..end]))
    }

    fn get_contents(&self) -> Result<PhpString, Thrown> {
        self.read(i64::MAX / 2)
    }

    fn get_metadata(&self, key: Option<&[u8]>) -> Value {
        let mut meta = PhpArray::new();
        meta.insert(Key::Str("seekable".into()), Value::Bool(self.is_seekable()));
        match key {
            None => Value::Array(meta),
            Some(key) => meta.get(&Key::Str(key.into())).cloned().unwrap_or_default(),
        }
    }
}

// --- Uri -------------------------------------------------------------------

#[derive(Clone, Default)]
struct SimpleUri {
    scheme: Vec<u8>,
    user_info: Vec<u8>,
    host: Vec<u8>,
    port: Option<i64>,
    path: Vec<u8>,
    query: Vec<u8>,
    fragment: Vec<u8>,
}

impl SimpleUri {
    const fn standard_port(&self) -> Option<i64> {
        match self.scheme.as_slice() {
            b"http" => Some(80),
            b"https" => Some(443),
            _ => None,
        }
    }

    fn shared(self) -> Uri {
        Arc::new(self)
    }
}

impl UriInterface for SimpleUri {
    fn get_scheme(&self) -> PhpString {
        self.scheme.clone().into()
    }

    fn get_authority(&self) -> PhpString {
        let mut authority = Vec::new();
        if !self.user_info.is_empty() {
            authority.extend_from_slice(&self.user_info);
            authority.push(b'@');
        }
        authority.extend_from_slice(&self.host);
        if let Some(port) = self.get_port() {
            authority.extend_from_slice(format!(":{port}").as_bytes());
        }
        authority.into()
    }

    fn get_user_info(&self) -> PhpString {
        self.user_info.clone().into()
    }

    fn get_host(&self) -> PhpString {
        self.host.clone().into()
    }

    fn get_port(&self) -> Option<i64> {
        self.port.filter(|port| Some(*port) != self.standard_port())
    }

    fn get_path(&self) -> PhpString {
        self.path.clone().into()
    }

    fn get_query(&self) -> PhpString {
        self.query.clone().into()
    }

    fn get_fragment(&self) -> PhpString {
        self.fragment.clone().into()
    }

    fn with_scheme(&self, scheme: &[u8]) -> Result<Uri, Thrown> {
        Ok(Self {
            scheme: scheme.to_ascii_lowercase(),
            ..self.clone()
        }
        .shared())
    }

    fn with_user_info(&self, user: &[u8], password: Option<&[u8]>) -> Result<Uri, Thrown> {
        let mut user_info = user.to_vec();
        if let Some(password) = password.filter(|p| !p.is_empty() && !user.is_empty()) {
            user_info.push(b':');
            user_info.extend_from_slice(password);
        }
        Ok(Self {
            user_info,
            ..self.clone()
        }
        .shared())
    }

    fn with_host(&self, host: &[u8]) -> Result<Uri, Thrown> {
        Ok(Self {
            host: host.to_ascii_lowercase(),
            ..self.clone()
        }
        .shared())
    }

    fn with_port(&self, port: Option<i64>) -> Result<Uri, Thrown> {
        if port.is_some_and(|port| !(0..=65535).contains(&port)) {
            return Err(invalid("Invalid port: must be between 0 and 65535"));
        }
        Ok(Self {
            port,
            ..self.clone()
        }
        .shared())
    }

    fn with_path(&self, path: &[u8]) -> Result<Uri, Thrown> {
        Ok(Self {
            path: path.to_vec(),
            ..self.clone()
        }
        .shared())
    }

    fn with_query(&self, query: &[u8]) -> Result<Uri, Thrown> {
        Ok(Self {
            query: query.to_vec(),
            ..self.clone()
        }
        .shared())
    }

    fn with_fragment(&self, fragment: &[u8]) -> Uri {
        Self {
            fragment: fragment.to_vec(),
            ..self.clone()
        }
        .shared()
    }

    fn to_php_string(&self) -> PhpString {
        let mut uri = Vec::new();
        if !self.scheme.is_empty() {
            uri.extend_from_slice(&self.scheme);
            uri.push(b':');
        }
        let authority = self.get_authority();
        if !authority.is_empty() {
            uri.extend_from_slice(b"//");
            uri.extend_from_slice(&authority);
        }
        uri.extend_from_slice(&self.path);
        if !self.query.is_empty() {
            uri.push(b'?');
            uri.extend_from_slice(&self.query);
        }
        if !self.fragment.is_empty() {
            uri.push(b'#');
            uri.extend_from_slice(&self.fragment);
        }
        uri.into()
    }
}

// --- Messages --------------------------------------------------------------

/// What every message holds.
#[derive(Clone)]
struct Message {
    version: PhpString,
    headers: Headers,
    body: Stream,
}

impl Message {
    fn new() -> Self {
        Self {
            version: "1.1".into(),
            headers: Vec::new(),
            body: MemoryStream::shared(b""),
        }
    }

    fn find(&self, name: &[u8]) -> Option<usize> {
        self.headers
            .iter()
            .position(|(n, _)| n.eq_ignore_ascii_case(name))
    }

    fn validate(name: &[u8], values: &[PhpString]) -> Result<(), Thrown> {
        if name.is_empty() || !name.iter().all(|b| b.is_ascii_graphic() && *b != b':') {
            return Err(invalid(
                "Header name must be an RFC 7230 compatible string.",
            ));
        }
        if values.is_empty()
            || values
                .iter()
                .any(|v| v.contains(&b'\n') || v.contains(&b'\r'))
        {
            return Err(invalid("Header value must be RFC 7230 compatible."));
        }
        Ok(())
    }

    fn with_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
        let values = value.into_values();
        Self::validate(name, &values)?;
        let mut copy = self.clone();
        copy.headers.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
        copy.headers.push((name.into(), values));
        Ok(copy)
    }

    fn with_added_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
        let values = value.into_values();
        Self::validate(name, &values)?;
        let mut copy = self.clone();
        match copy.find(name) {
            Some(i) => copy.headers[i].1.extend(values),
            None => copy.headers.push((name.into(), values)),
        }
        Ok(copy)
    }

    fn without_header(&self, name: &[u8]) -> Self {
        let mut copy = self.clone();
        copy.headers.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
        copy
    }

    fn header(&self, name: &[u8]) -> Vec<PhpString> {
        self.find(name)
            .map_or_else(Vec::new, |i| self.headers[i].1.clone())
    }
}

/// Implements `MessageInterface` for a type with a `message: Message`
/// field.
macro_rules! message {
    ($type:ty) => {
        impl MessageInterface for $type {
            fn get_protocol_version(&self) -> PhpString {
                self.message.version.clone()
            }

            fn with_protocol_version(&self, version: &[u8]) -> Result<Self, Thrown> {
                let mut copy = self.clone();
                copy.message.version = version.into();
                Ok(copy)
            }

            fn get_headers(&self) -> Headers {
                self.message.headers.clone()
            }

            fn has_header(&self, name: &[u8]) -> bool {
                self.message.find(name).is_some()
            }

            fn get_header(&self, name: &[u8]) -> Vec<PhpString> {
                self.message.header(name)
            }

            fn get_header_line(&self, name: &[u8]) -> PhpString {
                self.message
                    .header(name)
                    .iter()
                    .map(|v| v.as_bytes())
                    .collect::<Vec<_>>()
                    .join(&b","[..])
                    .into()
            }

            fn with_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
                Ok(Self {
                    message: self.message.with_header(name, value)?,
                    ..self.clone()
                })
            }

            fn with_added_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
                Ok(Self {
                    message: self.message.with_added_header(name, value)?,
                    ..self.clone()
                })
            }

            fn without_header(&self, name: &[u8]) -> Self {
                Self {
                    message: self.message.without_header(name),
                    ..self.clone()
                }
            }

            fn get_body(&self) -> Stream {
                Arc::clone(&self.message.body)
            }

            fn with_body(&self, body: Stream) -> Result<Self, Thrown> {
                let mut copy = self.clone();
                copy.message.body = body;
                Ok(copy)
            }
        }
    };
}

#[derive(Clone)]
struct Request {
    message: Message,
    method: PhpString,
    uri: Uri,
    target: Option<PhpString>,
}

impl Request {
    fn new(method: &str, uri: Uri) -> Self {
        Self {
            message: Message::new(),
            method: method.into(),
            uri,
            target: None,
        }
        .with_uri_host(false)
    }

    fn with_uri_host(mut self, preserve_host: bool) -> Self {
        let host = self.uri.get_host();
        if host.is_empty() || (preserve_host && !self.get_header_line(b"Host").is_empty()) {
            return self;
        }
        let mut value = host.to_vec();
        if let Some(port) = self.uri.get_port() {
            value.extend_from_slice(format!(":{port}").as_bytes());
        }
        // Host goes first, as RFC 7230 section 5.4 asks.
        self.message
            .headers
            .retain(|(n, _)| !n.eq_ignore_ascii_case(b"Host"));
        self.message
            .headers
            .insert(0, ("Host".into(), vec![value.into()]));
        self
    }
}

message!(Request);

impl RequestInterface for Request {
    fn get_request_target(&self) -> PhpString {
        if let Some(target) = &self.target {
            return target.clone();
        }
        let mut target = self.uri.get_path().to_vec();
        if target.is_empty() {
            target.push(b'/');
        }
        let query = self.uri.get_query();
        if !query.is_empty() {
            target.push(b'?');
            target.extend_from_slice(&query);
        }
        target.into()
    }

    fn with_request_target(&self, request_target: &[u8]) -> Result<Self, Thrown> {
        Ok(Self {
            target: Some(request_target.into()),
            ..self.clone()
        })
    }

    fn get_method(&self) -> PhpString {
        self.method.clone()
    }

    fn with_method(&self, method: &[u8]) -> Result<Self, Thrown> {
        if method.is_empty() {
            return Err(invalid("Method must be a non-empty string."));
        }
        Ok(Self {
            method: method.into(),
            ..self.clone()
        })
    }

    fn get_uri(&self) -> Uri {
        Arc::clone(&self.uri)
    }

    fn with_uri(&self, uri: Uri, preserve_host: bool) -> Result<Self, Thrown> {
        Ok(Self {
            uri,
            ..self.clone()
        }
        .with_uri_host(preserve_host))
    }
}

#[derive(Clone)]
struct Response {
    message: Message,
    status: i64,
    reason: PhpString,
}

message!(Response);

impl ResponseInterface for Response {
    fn get_status_code(&self) -> i64 {
        self.status
    }

    fn with_status(&self, code: i64, reason_phrase: &[u8]) -> Result<Self, Thrown> {
        if !(100..600).contains(&code) {
            return Err(invalid(
                "Status code must be an integer value between 1xx and 5xx.",
            ));
        }
        let reason = match (reason_phrase, code) {
            (b"", 404) => "Not Found".into(),
            (b"", 200) => "OK".into(),
            (phrase, _) => phrase.into(),
        };
        Ok(Self {
            status: code,
            reason,
            ..self.clone()
        })
    }

    fn get_reason_phrase(&self) -> PhpString {
        self.reason.clone()
    }
}

struct File {
    stream: Stream,
    moved: Mutex<bool>,
    size: Option<i64>,
    error: i64,
    client_filename: Option<PhpString>,
    client_media_type: Option<PhpString>,
}

impl UploadedFileInterface for File {
    fn get_stream(&self) -> Result<Stream, Thrown> {
        if *self.moved.lock().unwrap() {
            return Err(runtime(
                "Cannot retrieve stream after it has already been moved",
            ));
        }
        Ok(Arc::clone(&self.stream))
    }

    fn move_to(&self, target_path: &[u8]) -> Result<(), Thrown> {
        if target_path.is_empty() {
            return Err(invalid(
                "Invalid path provided for move operation; must be a non-empty string",
            ));
        }
        let mut moved = self.moved.lock().unwrap();
        if *moved {
            return Err(runtime("Cannot move file; already moved!"));
        }
        *moved = true;
        Ok(())
    }

    fn get_size(&self) -> Option<i64> {
        self.size
    }

    fn get_error(&self) -> i64 {
        self.error
    }

    fn get_client_filename(&self) -> Option<PhpString> {
        self.client_filename.clone()
    }

    fn get_client_media_type(&self) -> Option<PhpString> {
        self.client_media_type.clone()
    }
}

#[derive(Clone)]
struct ServerRequest {
    request: Request,
    message: Message,
    attributes: PhpArray,
    query: PhpArray,
    cookies: PhpArray,
    files: UploadedFiles,
    parsed_body: Value,
    server: PhpArray,
}

message!(ServerRequest);

impl ServerRequest {
    fn new(uri: Uri) -> Self {
        let request = Request::new("POST", uri);
        Self {
            message: request.message.clone(),
            request,
            attributes: PhpArray::new(),
            query: PhpArray::new(),
            cookies: PhpArray::new(),
            files: Vec::new(),
            parsed_body: Value::Null,
            server: PhpArray::new(),
        }
    }
}

impl RequestInterface for ServerRequest {
    fn get_request_target(&self) -> PhpString {
        self.request.get_request_target()
    }

    fn with_request_target(&self, request_target: &[u8]) -> Result<Self, Thrown> {
        Ok(Self {
            request: self.request.with_request_target(request_target)?,
            ..self.clone()
        })
    }

    fn get_method(&self) -> PhpString {
        self.request.get_method()
    }

    fn with_method(&self, method: &[u8]) -> Result<Self, Thrown> {
        Ok(Self {
            request: self.request.with_method(method)?,
            ..self.clone()
        })
    }

    fn get_uri(&self) -> Uri {
        self.request.get_uri()
    }

    fn with_uri(&self, uri: Uri, preserve_host: bool) -> Result<Self, Thrown> {
        Ok(Self {
            request: self.request.with_uri(uri, preserve_host)?,
            ..self.clone()
        })
    }
}

impl ServerRequestInterface for ServerRequest {
    fn get_server_params(&self) -> PhpArray {
        self.server.clone()
    }

    fn get_cookie_params(&self) -> PhpArray {
        self.cookies.clone()
    }

    fn with_cookie_params(&self, cookies: PhpArray) -> Self {
        Self {
            cookies,
            ..self.clone()
        }
    }

    fn get_query_params(&self) -> PhpArray {
        self.query.clone()
    }

    fn with_query_params(&self, query: PhpArray) -> Self {
        Self {
            query,
            ..self.clone()
        }
    }

    fn get_uploaded_files(&self) -> UploadedFiles {
        self.files.clone()
    }

    fn with_uploaded_files(&self, uploaded_files: UploadedFiles) -> Result<Self, Thrown> {
        Ok(Self {
            files: uploaded_files,
            ..self.clone()
        })
    }

    fn get_parsed_body(&self) -> Value {
        self.parsed_body.clone()
    }

    fn with_parsed_body(&self, data: Value) -> Result<Self, Thrown> {
        match data {
            Value::Null | Value::Array(_) | Value::Object(_) => Ok(Self {
                parsed_body: data,
                ..self.clone()
            }),
            _ => Err(invalid(
                "Parsed body value must be an array, an object, or null",
            )),
        }
    }

    fn get_attributes(&self) -> PhpArray {
        self.attributes.clone()
    }

    fn get_attribute(&self, name: &[u8], default: Value) -> Value {
        self.attributes
            .get(&Key::Str(name.into()))
            .cloned()
            .unwrap_or(default)
    }

    fn with_attribute(&self, name: &[u8], value: Value) -> Self {
        let mut copy = self.clone();
        copy.attributes.insert(Key::Str(name.into()), value);
        copy
    }

    fn without_attribute(&self, name: &[u8]) -> Self {
        let mut copy = self.clone();
        copy.attributes.remove(&Key::Str(name.into()));
        copy
    }
}

// --- Factory ---------------------------------------------------------------

/// One factory for everything, as most PSR-17 implementations ship it.
struct Factory;

impl Factory {
    /// A small `scheme://host[:port]/path?query#fragment` parser; it
    /// rejects what `parse_url()` rejects in these tests.
    fn parse(uri: &[u8]) -> Result<SimpleUri, Thrown> {
        let fail = || {
            invalid(&format!(
                "Unable to parse URI: {}",
                String::from_utf8_lossy(uri)
            ))
        };
        let mut parsed = SimpleUri::default();
        let mut rest = uri;
        if let Some(i) = rest.windows(3).position(|w| w == b"://") {
            parsed.scheme = rest[..i].to_ascii_lowercase();
            rest = &rest[i + 3..];
            let end = rest
                .iter()
                .position(|b| matches!(b, b'/' | b'?' | b'#'))
                .unwrap_or(rest.len());
            let (authority, tail) = rest.split_at(end);
            let (host, port) = match authority.iter().rposition(|b| *b == b':') {
                Some(c) => {
                    let digits = str::from_utf8(&authority[c + 1..]).map_err(|_| fail())?;
                    (
                        &authority[..c],
                        Some(digits.parse::<i64>().map_err(|_| fail())?),
                    )
                }
                None => (authority, None),
            };
            if host.is_empty() {
                return Err(fail());
            }
            parsed.host = host.to_ascii_lowercase();
            parsed.port = port;
            rest = tail;
        }
        if let Some(i) = rest.iter().position(|b| *b == b'#') {
            parsed.fragment = rest[i + 1..].to_vec();
            rest = &rest[..i];
        }
        if let Some(i) = rest.iter().position(|b| *b == b'?') {
            parsed.query = rest[i + 1..].to_vec();
            rest = &rest[..i];
        }
        parsed.path = rest.to_vec();
        Ok(parsed)
    }

    fn uri_of(&self, uri: UriArg) -> Result<Uri, Thrown> {
        match uri {
            UriArg::Uri(uri) => Ok(uri),
            UriArg::String(uri) => self.create_uri(&uri),
        }
    }
}

impl RequestFactoryInterface for Factory {
    type Request = Request;

    fn create_request(&self, method: &[u8], uri: UriArg) -> Result<Request, Thrown> {
        Ok(Request::new(
            &String::from_utf8_lossy(method),
            self.uri_of(uri)?,
        ))
    }
}

impl ResponseFactoryInterface for Factory {
    type Response = Response;

    fn create_response(&self, code: i64, reason_phrase: Option<&[u8]>) -> Result<Response, Thrown> {
        if !(100..=599).contains(&code) {
            return Err(invalid(
                "Status code has to be an integer between 100 and 599",
            ));
        }
        let reason = match (reason_phrase.unwrap_or_default(), code) {
            (b"", 200) => "OK".into(),
            (b"", 404) => "Not Found".into(),
            (phrase, _) => phrase.into(),
        };
        Ok(Response {
            message: Message::new(),
            status: code,
            reason,
        })
    }
}

impl ServerRequestFactoryInterface for Factory {
    type ServerRequest = ServerRequest;

    fn create_server_request(
        &self,
        method: &[u8],
        uri: UriArg,
        server_params: PhpArray,
    ) -> Result<ServerRequest, Thrown> {
        let mut request = ServerRequest::new(self.uri_of(uri)?);
        request.request.method = method.into();
        request.server = server_params;
        Ok(request)
    }
}

impl StreamFactoryInterface for Factory {
    fn create_stream(&self, content: &[u8]) -> Result<Stream, Thrown> {
        Ok(MemoryStream::shared(content))
    }

    fn create_stream_from_file(&self, filename: &[u8], mode: &[u8]) -> Result<Stream, Thrown> {
        if !matches!(mode.first(), Some(b'r' | b'w' | b'a' | b'x' | b'c')) {
            return Err(invalid(&format!(
                "The mode \"{}\" is invalid.",
                String::from_utf8_lossy(mode)
            )));
        }
        let path = String::from_utf8_lossy(filename).into_owned();
        let bytes = fs::read(&path).map_err(|_| {
            runtime(&format!(
                "The file \"{path}\" cannot be opened: No such file or directory"
            ))
        })?;
        Ok(MemoryStream::shared(&bytes))
    }

    fn create_stream_from_resource(&self, resource: Resource) -> Result<Stream, Thrown> {
        let bytes = php_stream::stream_get_contents(&resource, None, -1)
            .ok()
            .flatten()
            .unwrap_or_default();
        Ok(MemoryStream::shared(&bytes))
    }
}

impl UploadedFileFactoryInterface for Factory {
    fn create_uploaded_file(
        &self,
        stream: Stream,
        size: Option<i64>,
        error: i64,
        client_filename: Option<&[u8]>,
        client_media_type: Option<&[u8]>,
    ) -> Result<UploadedFile, Thrown> {
        if !stream.is_readable() {
            return Err(invalid("Stream is not readable"));
        }
        let size = match size {
            Some(size) => Some(size),
            None => stream.get_size()?,
        };
        Ok(Arc::new(File {
            stream,
            moved: Mutex::new(false),
            size,
            error,
            client_filename: client_filename.map(PhpString::from),
            client_media_type: client_media_type.map(PhpString::from),
        }))
    }
}

impl UriFactoryInterface for Factory {
    fn create_uri(&self, uri: &[u8]) -> Result<Uri, Thrown> {
        Ok(Self::parse(uri)?.shared())
    }
}

// --- Tests -----------------------------------------------------------------

#[test]
fn create_request_parses_a_uri_string() {
    let request = Factory
        .create_request(b"GET", "http://example.com:8080/a?b=c".into())
        .unwrap();
    assert_eq!(
        (
            request.get_method(),
            request.get_uri().to_php_string(),
            request.get_header_line(b"Host"),
        ),
        (
            "GET".into(),
            "http://example.com:8080/a?b=c".into(),
            "example.com:8080".into(),
        )
    );
}

#[test]
fn create_request_keeps_a_uri_object() {
    let uri = Factory.create_uri(b"https://example.com/x").unwrap();
    let request = Factory
        .create_request(b"POST", UriArg::from(Arc::clone(&uri)))
        .unwrap();
    assert!(Arc::ptr_eq(&request.get_uri(), &uri));
}

#[test]
fn create_request_throws_for_an_invalid_uri() {
    let error = Factory
        .create_request(b"GET", "http://:80".into())
        .err()
        .unwrap();
    assert_eq!(
        (error.class.as_str(), error.message),
        (
            "InvalidArgumentException",
            "Unable to parse URI: http://:80".into()
        )
    );
}

#[test]
fn create_response_uses_the_default_reason_phrase() {
    let response = Factory.create_response(200, None).unwrap();
    assert_eq!(
        (response.get_status_code(), response.get_reason_phrase()),
        (200, "OK".into())
    );
}

#[test]
fn create_response_keeps_a_given_reason_phrase() {
    let response = Factory.create_response(404, Some(b"Gone Away")).unwrap();
    assert_eq!(
        (response.get_status_code(), response.get_reason_phrase()),
        (404, "Gone Away".into())
    );
}

#[test]
fn create_response_throws_what_the_implementation_throws() {
    let error = Factory.create_response(700, None).err().unwrap();
    assert_eq!(error.class, "InvalidArgumentException");
}

#[test]
fn create_server_request_keeps_server_params_as_given() {
    let mut server = PhpArray::new();
    server.insert("REQUEST_METHOD", Value::from("PUT"));
    let request = Factory
        .create_server_request(b"GET", "/path".into(), server.clone())
        .unwrap();
    assert_eq!(
        (request.get_method(), request.get_server_params()),
        ("GET".into(), server)
    );
}

#[test]
fn create_stream_holds_the_content() {
    let stream = Factory.create_stream(b"abc").unwrap();
    assert_eq!(stream.to_php_string().unwrap(), PhpString::from("abc"));
}

#[test]
fn create_stream_from_file_reads_the_file() {
    let path = env::temp_dir().join(format!("psr-http-factory-{}.txt", process::id()));
    fs::write(&path, b"file body").unwrap();
    let stream = Factory
        .create_stream_from_file(path.to_string_lossy().as_bytes(), b"r")
        .unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(
        stream.to_php_string().unwrap(),
        PhpString::from("file body")
    );
}

#[test]
fn create_stream_from_file_throws_runtime_exception_for_a_missing_file() {
    let error = Factory
        .create_stream_from_file(b"/no/such/file", b"r")
        .err()
        .unwrap();
    assert_eq!(error.class, "RuntimeException");
}

#[test]
fn create_stream_from_file_throws_invalid_argument_for_an_invalid_mode() {
    let error = Factory
        .create_stream_from_file(b"/no/such/file", b"z")
        .err()
        .unwrap();
    assert_eq!(error.class, "InvalidArgumentException");
}

#[test]
fn create_stream_from_resource_reads_the_resource() {
    let stream = Factory
        .create_stream_from_resource(php_stream::temp_stream(b"from resource"))
        .unwrap();
    assert_eq!(
        stream.to_php_string().unwrap(),
        PhpString::from("from resource")
    );
}

#[test]
fn create_uploaded_file_reads_the_size_from_the_stream() {
    let file = Factory
        .create_uploaded_file(
            Factory.create_stream(b"12345").unwrap(),
            None,
            UPLOAD_ERR_OK,
            Some(b"a.txt"),
            Some(b"text/plain"),
        )
        .unwrap();
    assert_eq!(
        (
            file.get_size(),
            file.get_error(),
            file.get_client_filename(),
            file.get_client_media_type(),
        ),
        (Some(5), 0, Some("a.txt".into()), Some("text/plain".into()),)
    );
}

#[test]
fn create_uri_gives_the_components() {
    let uri = Factory.create_uri(b"https://example.com/p?q#f").unwrap();
    assert_eq!(
        (
            uri.get_scheme(),
            uri.get_host(),
            uri.get_path(),
            uri.get_query(),
            uri.get_fragment()
        ),
        (
            "https".into(),
            "example.com".into(),
            "/p".into(),
            "q".into(),
            "f".into()
        )
    );
}

#[test]
fn factories_work_through_trait_objects() {
    let streams: &dyn StreamFactoryInterface = &Factory;
    let uris: &dyn UriFactoryInterface = &Factory;
    let responses: &dyn ResponseFactoryInterface<Response = Response> = &Factory;
    assert_eq!(
        (
            streams
                .create_stream(b"x")
                .unwrap()
                .to_php_string()
                .unwrap(),
            uris.create_uri(b"/a").unwrap().get_path(),
            responses
                .create_response(204, None)
                .unwrap()
                .get_status_code(),
        ),
        (PhpString::from("x"), PhpString::from("/a"), 204)
    );
}
