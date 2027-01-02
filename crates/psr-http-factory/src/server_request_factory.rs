//! `ServerRequestFactoryInterface`: creates server-side requests.
//!
//! Upstream: psr/http-factory src/ServerRequestFactoryInterface.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown};
use psr_http_message::ServerRequestInterface;

use crate::request_factory::UriArg;

/// `Psr\Http\Message\ServerRequestFactoryInterface`: makes PSR-7 server
/// requests.
pub trait ServerRequestFactoryInterface {
    /// The server request type the factory creates.
    type ServerRequest: ServerRequestInterface;

    /// `createServerRequest()`: a new server request with this HTTP method,
    /// URI and SAPI parameters (PHP's default is `[]`). The server
    /// parameters are kept exactly as given: the method and URI are not
    /// read from them.
    ///
    /// Errs with the exception of the URI parser (`InvalidArgumentException`)
    /// when `uri` is a string that is not a valid URI.
    fn create_server_request(
        &self,
        method: &[u8],
        uri: UriArg,
        server_params: PhpArray,
    ) -> Result<Self::ServerRequest, Thrown>;
}
