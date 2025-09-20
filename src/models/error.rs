use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use serde_json::json;
use std::fmt;

#[derive(Debug)]
pub enum AppError {
    // 4xx Client Errors
    BadRequest(String),                  // 400
    Unauthorized(String),                // 401
    PaymentRequired(String),             // 402
    Forbidden(String),                   // 403
    NotFound(String),                    // 404
    MethodNotAllowed(String),            // 405
    NotAcceptable(String),               // 406
    ProxyAuthenticationRequired(String), // 407
    RequestTimeout(String),              // 408
    Conflict(String),                    // 409
    Gone(String),                        // 410
    LengthRequired(String),              // 411
    PreconditionFailed(String),          // 412
    PayloadTooLarge(String),             // 413
    UriTooLong(String),                  // 414
    UnsupportedMediaType(String),        // 415
    RangeNotSatisfiable(String),         // 416
    ExpectationFailed(String),           // 417
    ImATeapot(String),                   // 418
    MisdirectedRequest(String),          // 421
    UnprocessableEntity(String),         // 422
    Locked(String),                      // 423
    FailedDependency(String),            // 424
    TooEarly(String),                    // 425
    UpgradeRequired(String),             // 426
    PreconditionRequired(String),        // 428
    TooManyRequests(String),             // 429
    RequestHeaderFieldsTooLarge(String), // 431
    UnavailableForLegalReasons(String),  // 451

    // 5xx Server Errors
    InternalServerError(String),           // 500
    NotImplemented(String),                // 501
    BadGateway(String),                    // 502
    ServiceUnavailable(String),            // 503
    GatewayTimeout(String),                // 504
    HttpVersionNotSupported(String),       // 505
    VariantAlsoNegotiates(String),         // 506
    InsufficientStorage(String),           // 507
    LoopDetected(String),                  // 508
    NotExtended(String),                   // 510
    NetworkAuthenticationRequired(String), // 511

    // Custom application errors
    DatabaseError(String),
    JwtError(String),
    OAuthError(String),
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    success: bool,
    message: String,
    status_code: u16,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status_code = match self {
            // 4xx Client Errors
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            AppError::PaymentRequired(_) => StatusCode::PAYMENT_REQUIRED,
            AppError::Forbidden(_) => StatusCode::FORBIDDEN,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::MethodNotAllowed(_) => StatusCode::METHOD_NOT_ALLOWED,
            AppError::NotAcceptable(_) => StatusCode::NOT_ACCEPTABLE,
            AppError::ProxyAuthenticationRequired(_) => StatusCode::PROXY_AUTHENTICATION_REQUIRED,
            AppError::RequestTimeout(_) => StatusCode::REQUEST_TIMEOUT,
            AppError::Conflict(_) => StatusCode::CONFLICT,
            AppError::Gone(_) => StatusCode::GONE,
            AppError::LengthRequired(_) => StatusCode::LENGTH_REQUIRED,
            AppError::PreconditionFailed(_) => StatusCode::PRECONDITION_FAILED,
            AppError::PayloadTooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
            AppError::UriTooLong(_) => StatusCode::URI_TOO_LONG,
            AppError::UnsupportedMediaType(_) => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            AppError::RangeNotSatisfiable(_) => StatusCode::RANGE_NOT_SATISFIABLE,
            AppError::ExpectationFailed(_) => StatusCode::EXPECTATION_FAILED,
            AppError::ImATeapot(_) => StatusCode::IM_A_TEAPOT,
            AppError::MisdirectedRequest(_) => StatusCode::MISDIRECTED_REQUEST,
            AppError::UnprocessableEntity(_) => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::Locked(_) => StatusCode::LOCKED,
            AppError::FailedDependency(_) => StatusCode::FAILED_DEPENDENCY,
            AppError::TooEarly(_) => StatusCode::TOO_EARLY,
            AppError::UpgradeRequired(_) => StatusCode::UPGRADE_REQUIRED,
            AppError::PreconditionRequired(_) => StatusCode::PRECONDITION_REQUIRED,
            AppError::TooManyRequests(_) => StatusCode::TOO_MANY_REQUESTS,
            AppError::RequestHeaderFieldsTooLarge(_) => StatusCode::REQUEST_HEADER_FIELDS_TOO_LARGE,
            AppError::UnavailableForLegalReasons(_) => StatusCode::UNAVAILABLE_FOR_LEGAL_REASONS,

            // 5xx Server Errors
            AppError::InternalServerError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::NotImplemented(_) => StatusCode::NOT_IMPLEMENTED,
            AppError::BadGateway(_) => StatusCode::BAD_GATEWAY,
            AppError::ServiceUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            AppError::GatewayTimeout(_) => StatusCode::GATEWAY_TIMEOUT,
            AppError::HttpVersionNotSupported(_) => StatusCode::HTTP_VERSION_NOT_SUPPORTED,
            AppError::VariantAlsoNegotiates(_) => StatusCode::VARIANT_ALSO_NEGOTIATES,
            AppError::InsufficientStorage(_) => StatusCode::INSUFFICIENT_STORAGE,
            AppError::LoopDetected(_) => StatusCode::LOOP_DETECTED,
            AppError::NotExtended(_) => StatusCode::NOT_EXTENDED,
            AppError::NetworkAuthenticationRequired(_) => {
                StatusCode::NETWORK_AUTHENTICATION_REQUIRED
            }

            // Custom application errors
            AppError::DatabaseError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::JwtError(_) => StatusCode::UNAUTHORIZED,
            AppError::OAuthError(_) => StatusCode::BAD_REQUEST,
        };

        let error_response = ErrorResponse {
            success: false,
            message: self.to_string(),
            status_code: status_code.as_u16(),
        };

        (status_code, Json(error_response)).into_response()
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            // 4xx Client Errors
            AppError::BadRequest(msg) => msg,
            AppError::Unauthorized(msg) => msg,
            AppError::PaymentRequired(msg) => msg,
            AppError::Forbidden(msg) => msg,
            AppError::NotFound(msg) => msg,
            AppError::MethodNotAllowed(msg) => msg,
            AppError::NotAcceptable(msg) => msg,
            AppError::ProxyAuthenticationRequired(msg) => msg,
            AppError::RequestTimeout(msg) => msg,
            AppError::Conflict(msg) => msg,
            AppError::Gone(msg) => msg,
            AppError::LengthRequired(msg) => msg,
            AppError::PreconditionFailed(msg) => msg,
            AppError::PayloadTooLarge(msg) => msg,
            AppError::UriTooLong(msg) => msg,
            AppError::UnsupportedMediaType(msg) => msg,
            AppError::RangeNotSatisfiable(msg) => msg,
            AppError::ExpectationFailed(msg) => msg,
            AppError::ImATeapot(msg) => msg,
            AppError::MisdirectedRequest(msg) => msg,
            AppError::UnprocessableEntity(msg) => msg,
            AppError::Locked(msg) => msg,
            AppError::FailedDependency(msg) => msg,
            AppError::TooEarly(msg) => msg,
            AppError::UpgradeRequired(msg) => msg,
            AppError::PreconditionRequired(msg) => msg,
            AppError::TooManyRequests(msg) => msg,
            AppError::RequestHeaderFieldsTooLarge(msg) => msg,
            AppError::UnavailableForLegalReasons(msg) => msg,

            // 5xx Server Errors
            AppError::InternalServerError(msg) => msg,
            AppError::NotImplemented(msg) => msg,
            AppError::BadGateway(msg) => msg,
            AppError::ServiceUnavailable(msg) => msg,
            AppError::GatewayTimeout(msg) => msg,
            AppError::HttpVersionNotSupported(msg) => msg,
            AppError::VariantAlsoNegotiates(msg) => msg,
            AppError::InsufficientStorage(msg) => msg,
            AppError::LoopDetected(msg) => msg,
            AppError::NotExtended(msg) => msg,
            AppError::NetworkAuthenticationRequired(msg) => msg,

            // Custom application errors
            AppError::DatabaseError(msg) => msg,
            AppError::JwtError(msg) => msg,
            AppError::OAuthError(msg) => msg,
        };
        write!(f, "{}", message)
    }
}

// Helper functions to create specific errors

// 4xx Client Errors
pub fn create_bad_request_error(message: &str) -> AppError {
    AppError::BadRequest(message.to_string())
}

pub fn create_unauthorized_error(message: &str) -> AppError {
    AppError::Unauthorized(message.to_string())
}

pub fn create_payment_required_error(message: &str) -> AppError {
    AppError::PaymentRequired(message.to_string())
}

pub fn create_forbidden_error(message: &str) -> AppError {
    AppError::Forbidden(message.to_string())
}

pub fn create_not_found_error(message: &str) -> AppError {
    AppError::NotFound(message.to_string())
}

pub fn create_method_not_allowed_error(message: &str) -> AppError {
    AppError::MethodNotAllowed(message.to_string())
}

pub fn create_not_acceptable_error(message: &str) -> AppError {
    AppError::NotAcceptable(message.to_string())
}

pub fn create_proxy_authentication_required_error(message: &str) -> AppError {
    AppError::ProxyAuthenticationRequired(message.to_string())
}

pub fn create_request_timeout_error(message: &str) -> AppError {
    AppError::RequestTimeout(message.to_string())
}

pub fn create_conflict_error(message: &str) -> AppError {
    AppError::Conflict(message.to_string())
}

pub fn create_gone_error(message: &str) -> AppError {
    AppError::Gone(message.to_string())
}

pub fn create_length_required_error(message: &str) -> AppError {
    AppError::LengthRequired(message.to_string())
}

pub fn create_precondition_failed_error(message: &str) -> AppError {
    AppError::PreconditionFailed(message.to_string())
}

pub fn create_payload_too_large_error(message: &str) -> AppError {
    AppError::PayloadTooLarge(message.to_string())
}

pub fn create_uri_too_long_error(message: &str) -> AppError {
    AppError::UriTooLong(message.to_string())
}

pub fn create_unsupported_media_type_error(message: &str) -> AppError {
    AppError::UnsupportedMediaType(message.to_string())
}

pub fn create_range_not_satisfiable_error(message: &str) -> AppError {
    AppError::RangeNotSatisfiable(message.to_string())
}

pub fn create_expectation_failed_error(message: &str) -> AppError {
    AppError::ExpectationFailed(message.to_string())
}

pub fn create_im_a_teapot_error(message: &str) -> AppError {
    AppError::ImATeapot(message.to_string())
}

pub fn create_misdirected_request_error(message: &str) -> AppError {
    AppError::MisdirectedRequest(message.to_string())
}

pub fn create_unprocessable_entity_error(message: &str) -> AppError {
    AppError::UnprocessableEntity(message.to_string())
}

pub fn create_locked_error(message: &str) -> AppError {
    AppError::Locked(message.to_string())
}

pub fn create_failed_dependency_error(message: &str) -> AppError {
    AppError::FailedDependency(message.to_string())
}

pub fn create_too_early_error(message: &str) -> AppError {
    AppError::TooEarly(message.to_string())
}

pub fn create_upgrade_required_error(message: &str) -> AppError {
    AppError::UpgradeRequired(message.to_string())
}

pub fn create_precondition_required_error(message: &str) -> AppError {
    AppError::PreconditionRequired(message.to_string())
}

pub fn create_too_many_requests_error(message: &str) -> AppError {
    AppError::TooManyRequests(message.to_string())
}

pub fn create_request_header_fields_too_large_error(message: &str) -> AppError {
    AppError::RequestHeaderFieldsTooLarge(message.to_string())
}

pub fn create_unavailable_for_legal_reasons_error(message: &str) -> AppError {
    AppError::UnavailableForLegalReasons(message.to_string())
}

// 5xx Server Errors
pub fn create_internal_server_error(message: &str) -> AppError {
    AppError::InternalServerError(message.to_string())
}

pub fn create_not_implemented_error(message: &str) -> AppError {
    AppError::NotImplemented(message.to_string())
}

pub fn create_bad_gateway_error(message: &str) -> AppError {
    AppError::BadGateway(message.to_string())
}

pub fn create_service_unavailable_error(message: &str) -> AppError {
    AppError::ServiceUnavailable(message.to_string())
}

pub fn create_gateway_timeout_error(message: &str) -> AppError {
    AppError::GatewayTimeout(message.to_string())
}

pub fn create_http_version_not_supported_error(message: &str) -> AppError {
    AppError::HttpVersionNotSupported(message.to_string())
}

pub fn create_variant_also_negotiates_error(message: &str) -> AppError {
    AppError::VariantAlsoNegotiates(message.to_string())
}

pub fn create_insufficient_storage_error(message: &str) -> AppError {
    AppError::InsufficientStorage(message.to_string())
}

pub fn create_loop_detected_error(message: &str) -> AppError {
    AppError::LoopDetected(message.to_string())
}

pub fn create_not_extended_error(message: &str) -> AppError {
    AppError::NotExtended(message.to_string())
}

pub fn create_network_authentication_required_error(message: &str) -> AppError {
    AppError::NetworkAuthenticationRequired(message.to_string())
}

// Custom application errors
pub fn create_database_error(message: &str) -> AppError {
    AppError::DatabaseError(message.to_string())
}

pub fn create_jwt_error(message: &str) -> AppError {
    AppError::JwtError(message.to_string())
}

pub fn create_oauth_error(message: &str) -> AppError {
    AppError::OAuthError(message.to_string())
}

#[derive(Debug)]
pub enum AuthError {
    WrongCredentials,
    MissingCredentials,
    TokenCreation,
    InvalidToken,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AuthError::WrongCredentials => (StatusCode::UNAUTHORIZED, "Wrong credentials"),
            AuthError::MissingCredentials => (StatusCode::BAD_REQUEST, "Missing credentials"),
            AuthError::TokenCreation => (StatusCode::INTERNAL_SERVER_ERROR, "Token creation error"),
            AuthError::InvalidToken => (StatusCode::BAD_REQUEST, "Invalid token"),
        };
        let body = Json(json!({
            "error": error_message,
        }));
        (status, body).into_response()
    }
}
