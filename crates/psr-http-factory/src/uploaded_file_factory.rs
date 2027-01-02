//! `UploadedFileFactoryInterface`: creates uploaded files.
//!
//! Upstream: psr/http-factory src/UploadedFileFactoryInterface.php

use php2rs_compatibility_tools::value::Thrown;
use psr_http_message::{Stream, UploadedFile};

/// PHP's `UPLOAD_ERR_OK`: the default error code of
/// `createUploadedFile()`.
pub const UPLOAD_ERR_OK: i64 = 0;

/// `Psr\Http\Message\UploadedFileFactoryInterface`: makes PSR-7 uploaded files.
pub trait UploadedFileFactoryInterface {
    /// `createUploadedFile()`: a new uploaded file over `stream`. Without
    /// a `size`, the factory reads the size of the file. PHP's defaults:
    /// no size, [`UPLOAD_ERR_OK`], no client file name and no client media
    /// type.
    ///
    /// Errs with `InvalidArgumentException` when the file resource is not
    /// readable.
    fn create_uploaded_file(
        &self,
        stream: Stream,
        size: Option<i64>,
        error: i64,
        client_filename: Option<&[u8]>,
        client_media_type: Option<&[u8]>,
    ) -> Result<UploadedFile, Thrown>;
}
