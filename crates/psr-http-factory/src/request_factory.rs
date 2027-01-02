//! `RequestFactoryInterface`: creates client-side requests.
//!
//! Upstream: psr/http-factory src/RequestFactoryInterface.php

use php2rs_compatibility_tools::value::{PhpString, Thrown};
use psr_http_message::{RequestInterface, Uri};

/// The `UriInterface|string` URI argument of `createRequest()` and
/// `createServerRequest()`.
#[derive(Clone)]
pub enum UriArg {
    /// A `UriInterface`.
    Uri(Uri),
    /// A string, from which the factory MUST create a `UriInterface`.
    String(PhpString),
}

impl From<Uri> for UriArg {
    fn from(uri: Uri) -> Self {
        Self::Uri(uri)
    }
}

impl From<&str> for UriArg {
    fn from(uri: &str) -> Self {
        Self::String(uri.into())
    }
}

impl From<&[u8]> for UriArg {
    fn from(uri: &[u8]) -> Self {
        Self::String(uri.into())
    }
}

impl From<PhpString> for UriArg {
    fn from(uri: PhpString) -> Self {
        Self::String(uri)
    }
}

/// `Psr\Http\Message\RequestFactoryInterface`: makes PSR-7 requests.
pub trait RequestFactoryInterface {
    /// The request type the factory creates.
    type Request: RequestInterface;

    /// `createRequest()`: a new request with this HTTP method and URI.
    ///
    /// Errs with the exception of the URI parser (`InvalidArgumentException`)
    /// when `uri` is a string that is not a valid URI.
    fn create_request(&self, method: &[u8], uri: UriArg) -> Result<Self::Request, Thrown>;
}
