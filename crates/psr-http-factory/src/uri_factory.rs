//! `UriFactoryInterface`: creates URIs.
//!
//! Upstream: psr/http-factory src/UriFactoryInterface.php

use php2rs_compatibility_tools::value::Thrown;
use psr_http_message::Uri;

/// `Psr\Http\Message\UriFactoryInterface`: makes PSR-7 URIs.
pub trait UriFactoryInterface {
    /// `createUri()`: a new URI from this string (PHP's default is `''`).
    ///
    /// Errs with `InvalidArgumentException` when the string cannot be
    /// parsed.
    fn create_uri(&self, uri: &[u8]) -> Result<Uri, Thrown>;
}
