

use anyhow::Ok;
use bytes::Bytes;

pub use crate::Result;

pub type StatusCode = u16;

#[derive(Clone, Default)]
pub struct Response {
    pub(crate) status_code: StatusCode,
    pub(crate) content: Bytes,
}

impl Response {
    // TOD: remove testing.
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }

    pub fn ok(mut self) -> Result<Self> {
        self.status_code = HTTP_OK;
        Ok(self)
    }

    pub fn status(mut self, code: StatusCode) -> Self {
        self.status_code = code;
        self
    }

    pub fn result(self) -> Result<Self>  {
        Ok(self)
    }

    pub fn body(mut self, body: impl Into<Bytes>) -> Self {
        self.content = body.into();
        self
    }
}

pub const HTTP_CONTINUE: StatusCode = 100;
pub const HTTP_SWITCHING_PROTOCOLS: StatusCode = 101;
pub const HTTP_PROCESSING: StatusCode = 102;
pub const HTTP_EARLY_HINTS: StatusCode = 103;
pub const HTTP_OK: StatusCode = 200;
pub const HTTP_CREATED: StatusCode = 201;
pub const HTTP_ACCEPTED: StatusCode = 202;
pub const HTTP_NON_AUTHORITATIVE_INFORMATION: StatusCode = 203;
pub const HTTP_NO_CONTENT: StatusCode = 204;
pub const HTTP_RESET_CONTENT: StatusCode = 205;
pub const HTTP_PARTIAL_CONTENT: StatusCode = 206;
pub const HTTP_MULTI_STATUS: StatusCode = 207;
pub const HTTP_ALREADY_REPORTED: StatusCode = 208;
pub const HTTP_IM_USED: StatusCode = 226;
pub const HTTP_MULTIPLE_CHOICES: StatusCode = 300;
pub const HTTP_MOVED_PERMANENTLY: StatusCode = 301;
pub const HTTP_FOUND: StatusCode = 302;
pub const HTTP_SEE_OTHER: StatusCode = 303;
pub const HTTP_NOT_MODIFIED: StatusCode = 304;
pub const HTTP_USE_PROXY: StatusCode = 305;
pub const HTTP_TEMPORARY_REDIRECT: StatusCode = 307;
pub const HTTP_PERMANENT_REDIRECT: StatusCode = 308;
pub const HTTP_BAD_REQUEST: StatusCode = 400;
pub const HTTP_UNAUTHORIZED: StatusCode = 401;
pub const HTTP_PAYMENT_REQUIRED: StatusCode = 402;
pub const HTTP_FORBIDDEN: StatusCode = 403;
pub const HTTP_NOT_FOUND: StatusCode = 404;
pub const HTTP_METHOD_NOT_ALLOWED: StatusCode = 405;
pub const HTTP_NOT_ACCEPTABLE: StatusCode = 406;
pub const HTTP_PROXY_AUTHENTICATION_REQUIRED: StatusCode = 407;
pub const HTTP_REQUEST_TIMEOUT: StatusCode = 408;
pub const HTTP_CONFLICT: StatusCode = 409;
pub const HTTP_GONE: StatusCode = 410;
pub const HTTP_LENGTH_REQUIRED: StatusCode = 411;
pub const HTTP_PRECONDITION_FAILED: StatusCode = 412;
pub const HTTP_CONTENT_TOO_LARGE: StatusCode = 413;
pub const HTTP_URI_TOO_LONG: StatusCode = 414;
pub const HTTP_UNSUPPORTED_MEDIA_TYPE: StatusCode = 415;
pub const HTTP_RANGE_NOT_SATISFIABLE: StatusCode = 416;
pub const HTTP_EXPECTATION_FAILED: StatusCode = 417;
pub const HTTP_IM_A_TEAPOT: StatusCode = 418;
pub const HTTP_MISDIRECTED_REQUEST: StatusCode = 421;
pub const HTTP_UNPROCESSABLE_CONTENT: StatusCode = 422;
pub const HTTP_LOCKED: StatusCode = 423;
pub const HTTP_FAILED_DEPENDENCY: StatusCode = 424;
pub const HTTP_TOO_EARLY: StatusCode = 425;
pub const HTTP_UPGRADE_REQUIRED: StatusCode = 426;
pub const HTTP_PRECONDITION_REQUIRED: StatusCode = 428;
pub const HTTP_TOO_MANY_REQUESTS: StatusCode = 429;
pub const HTTP_REQUEST_HEADER_FIELDS_TOO_LARGE: StatusCode = 431;
pub const HTTP_UNAVAILABLE_FOR_LEGAL_REASONS: StatusCode = 451;
pub const HTTP_INTERNAL_SERVER_ERROR: StatusCode = 500;
pub const HTTP_NOT_IMPLEMENTED: StatusCode = 501;
pub const HTTP_BAD_GATEWAY: StatusCode = 502;
pub const HTTP_SERVICE_UNAVAILABLE: StatusCode = 503;
pub const HTTP_GATEWAY_TIMEOUT: StatusCode = 504;
pub const HTTP_HTTP_VERSION_NOT_SUPPORTED: StatusCode = 505;
pub const HTTP_VARIANT_ALSO_NEGOTIATES: StatusCode = 506;
pub const HTTP_INSUFFICIENT_STORAGE: StatusCode = 507;
pub const HTTP_LOOP_DETECTED: StatusCode = 508;
pub const HTTP_NOT_EXTENDED: StatusCode = 510;
pub const HTTP_NETWORK_AUTHENTICATION_REQUIRED: StatusCode = 511;
