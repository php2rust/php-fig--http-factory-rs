//! `StreamFactoryInterface`: creates streams.
//!
//! Upstream: psr/http-factory src/StreamFactoryInterface.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_compatibility_tools::value::stream::Resource;
use psr_http_message::Stream;

/// `Psr\Http\Message\StreamFactoryInterface`: makes PSR-7 streams.
pub trait StreamFactoryInterface {
    /// `createStream()`: a new stream with this content (PHP's default is
    /// `''`). The stream SHOULD use a temporary resource.
    ///
    /// The interface documents no exception; what an implementation throws
    /// goes to the caller.
    fn create_stream(&self, content: &[u8]) -> Result<Stream, Thrown>;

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
    /// The interface documents no exception; what an implementation throws
    /// goes to the caller. A value that is not a stream resource, for which
    /// implementations throw `InvalidArgumentException`, cannot be given.
    fn create_stream_from_resource(&self, resource: Resource) -> Result<Stream, Thrown>;
}
