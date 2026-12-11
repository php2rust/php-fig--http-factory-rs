//! `StreamFactoryInterface`: creates streams.
//!
//! Upstream: psr/http-factory src/StreamFactoryInterface.php

use php_value::Thrown;
use php_value::stream::Resource;
use psr_http_message::Stream;

/// `Psr\Http\Message\StreamFactoryInterface`.
pub trait StreamFactoryInterface {
    /// `createStream()`: a new stream with this content (PHP's default is
    /// `''`). The stream SHOULD use a temporary resource.
    fn create_stream(&self, content: &[u8]) -> Stream;

    /// `createStreamFromFile()`: a stream over the file or stream URI
    /// `filename`, opened with `mode` as `fopen()` takes it (PHP's default
    /// is `'r'`).
    ///
    /// Errs with `RuntimeException` when the file cannot be opened and with
    /// `InvalidArgumentException` when the mode is invalid.
    fn create_stream_from_file(&self, filename: &[u8], mode: &[u8]) -> Result<Stream, Thrown>;

    /// `createStreamFromResource()`: a stream over an open PHP resource,
    /// which MUST be readable and may be writable.
    ///
    /// The interface documents no exception, but PHP implementations
    /// throw `InvalidArgumentException` for a value that is not a stream
    /// resource; a [`Resource`] always is one, so this cannot fail.
    fn create_stream_from_resource(&self, resource: Resource) -> Stream;
}
