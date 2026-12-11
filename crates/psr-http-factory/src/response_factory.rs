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
    fn create_response(&self, code: i64, reason_phrase: &[u8]) -> Self::Response;
}
