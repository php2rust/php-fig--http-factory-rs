//! Port of psr/http-factory (PSR-17): the factory interfaces that create
//! PSR-7 requests, responses, server requests, streams, uploaded files and
//! URIs.
//!
//! Each PHP interface is a trait. Requests, responses and server requests
//! are concrete types in psr-http-message (their `with*()` methods return
//! `Self`), so each factory names the type it creates as an associated
//! type. Streams, URIs and uploaded files are shared trait objects there
//! ([`Stream`], [`Uri`], [`UploadedFile`]), so the factories return those.
//!
//! A method that the interface documents with `@throws`, or that must
//! parse a URI string, returns `Result<_, Thrown>`; the error is the
//! exception the implementation throws (`InvalidArgumentException` or
//! `RuntimeException`).
//!
//! psr/http-factory copyright (c) 2018 PHP-FIG; MIT.
//!
//! Upstream: none

#![forbid(unsafe_code)]

pub mod request_factory;
pub mod response_factory;
pub mod server_request_factory;
pub mod stream_factory;
pub mod uploaded_file_factory;
pub mod uri_factory;

pub use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown};
pub use psr_http_message::{Stream, UploadedFile, Uri};
pub use request_factory::{RequestFactoryInterface, UriArg};
pub use response_factory::ResponseFactoryInterface;
pub use server_request_factory::ServerRequestFactoryInterface;
pub use stream_factory::StreamFactoryInterface;
pub use uploaded_file_factory::{UPLOAD_ERR_OK, UploadedFileFactoryInterface};
pub use uri_factory::UriFactoryInterface;

/// `Psr\Http\Message\RequestFactoryInterface`.
pub const REQUEST_FACTORY_INTERFACE: &str = "Psr\\Http\\Message\\RequestFactoryInterface";
/// `Psr\Http\Message\ResponseFactoryInterface`.
pub const RESPONSE_FACTORY_INTERFACE: &str = "Psr\\Http\\Message\\ResponseFactoryInterface";
/// `Psr\Http\Message\ServerRequestFactoryInterface`.
pub const SERVER_REQUEST_FACTORY_INTERFACE: &str =
    "Psr\\Http\\Message\\ServerRequestFactoryInterface";
/// `Psr\Http\Message\StreamFactoryInterface`.
pub const STREAM_FACTORY_INTERFACE: &str = "Psr\\Http\\Message\\StreamFactoryInterface";
/// `Psr\Http\Message\UploadedFileFactoryInterface`.
pub const UPLOADED_FILE_FACTORY_INTERFACE: &str =
    "Psr\\Http\\Message\\UploadedFileFactoryInterface";
/// `Psr\Http\Message\UriFactoryInterface`.
pub const URI_FACTORY_INTERFACE: &str = "Psr\\Http\\Message\\UriFactoryInterface";
