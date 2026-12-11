# PSR-17 HTTP factory interfaces

Private workspace crate: a port of `psr/http-factory` 1.1.0 (`2b4765fd`),
the version symfony/http-client's Psr18Client tests install. MIT;
psr/http-factory copyright PHP-FIG. Unofficial.

| Contract | Source | Evidence |
|---|---|---|
| `RequestFactoryInterface`: `createRequest()` from a method and a `UriInterface\|string` (`UriArg`) | `RequestFactoryInterface.php` | `tests/main.rs` implements it |
| `ResponseFactoryInterface`: `createResponse()` from a code and a reason phrase (`None` = argument omitted) | `ResponseFactoryInterface.php` | `tests/main.rs` |
| `ServerRequestFactoryInterface`: `createServerRequest()`, server parameters kept as given | `ServerRequestFactoryInterface.php` | `tests/main.rs` |
| `StreamFactoryInterface`: from a string, a file and mode, or a php-value `Resource` | `StreamFactoryInterface.php` | `tests/main.rs` |
| `UploadedFileFactoryInterface` (`UPLOAD_ERR_OK` is the default error) | `UploadedFileFactoryInterface.php` | `tests/main.rs` |
| `UriFactoryInterface` | `UriFactoryInterface.php` | `tests/main.rs` |
| The interface names, for implementations' `instanceof` | all | Constants only |

The package has no PHPUnit tests upstream (`parity/psr/http-factory.tsv`
is empty).

Rust shape:

- Method names are the PHP names in snake case; PHP strings are bytes
  (`&[u8]` in). PHP's default arguments are explicit arguments.
- Requests, responses and server requests are concrete types (their
  `with*()` methods return `Self`), so a factory names the type it makes
  as an associated type. Streams, URIs and uploaded files are the shared
  trait objects of psr-http-message (`Stream`, `Uri`, `UploadedFile`).
- A method documented with `@throws`, and the two that parse a URI
  string (`createRequest()`, `createServerRequest()`), return
  `Result<_, Thrown>`.
