# Differences from PHP

This is the list of the known differences between `php2rs-php-fig-http-factory` and `psr/http-factory` 1.1.0.
Each one has its reason, and the test that fixes the behaviour of the port.
"Types" in the last column means that the compiler enforces it.

Review: the list was made from the source, the notes and the tests of the port on
2026-12-26. It waits for the approval of the owner.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | An argument has a default value, for example `createResponse(200)`. | The caller gives each argument. `None` for the reason phrase means that the argument is not given. | Rust has no default arguments. | `main.rs::create_response_uses_the_default_reason_phrase` |
| 2 | A factory returns an object with the interface; its class can change from call to call. | A factory names one type for its requests, responses and server requests. Streams, URIs and uploaded files are shared handles of any type. | The `with*()` methods of a message return its own type. | `main.rs::factories_work_through_trait_objects`, Types |
| 3 | `$uri` is a `UriInterface` or a string; another type is a `TypeError`. | `$uri` is the enum `UriArg`. Another type does not compile. | Rust types. | `main.rs::create_request_keeps_a_uri_object`, Types |
