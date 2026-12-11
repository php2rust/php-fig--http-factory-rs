//! `ResponseFactoryInterface`: creates responses.
//!
//! Upstream: psr/http-factory src/ResponseFactoryInterface.php

use psr_http_message::ResponseInterface;

/// `Psr\Http\Message\ResponseFactoryInterface`.
pub trait ResponseFactoryInterface {
    /// The response type the factory creates.
    type Response: ResponseInterface;

    /// `createResponse()`: a new response with this status code and reason
    /// phrase. PHP's defaults are `200` and `''`; for an empty reason
    /// phrase, implementations MAY use the one the HTTP specification
    /// suggests for the code.
    ///
    /// `None` is a call without the reason phrase argument, which PHP gives
    /// the default `''`. Some implementations (nyholm/psr7) tell the two
    /// apart with `func_num_args()`: only an omitted argument gets the
    /// suggested phrase.
    fn create_response(&self, code: i64, reason_phrase: Option<&[u8]>) -> Self::Response;
}
