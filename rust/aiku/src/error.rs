//! One error shape for everything: the gateway's `{ error: { code, detail } }`, and the
//! same shape for what goes wrong on this side (no sign-in, no network, a cancelled write).

use std::fmt;

use serde_json::{json, Value};

/// The gateway's codes (contract section 2) and the client's own, which start with `CLI_`.
pub mod code {
    pub const FORBIDDEN: &str = "OPS_FORBIDDEN";
    pub const NOT_FOUND: &str = "OPS_NOT_FOUND";
    pub const AMBIGUOUS: &str = "OPS_AMBIGUOUS";
    pub const INVALID_ARGS: &str = "OPS_INVALID_ARGS";
    pub const UNAVAILABLE: &str = "OPS_UNAVAILABLE";
    pub const UNAUTHENTICATED: &str = "UNAUTHENTICATED";
    /// The network or the server failed before an answer in the contract's shape came back.
    pub const NETWORK: &str = "CLI_NETWORK";
    /// The request was sent and no answer of the gateway's own came back, so a write may
    /// have been saved.
    pub const UNANSWERED: &str = "CLI_UNANSWERED";
    /// The arguments on the command line could not be read.
    pub const USAGE: &str = "CLI_USAGE";
    /// A write needs a yes and none was given.
    pub const CONFIRM_REQUIRED: &str = "CLI_CONFIRM_REQUIRED";
    /// The person said no.
    pub const CANCELLED: &str = "CLI_CANCELLED";
    /// The device sign-in was refused or ran out of time.
    pub const LOGIN_FAILED: &str = "CLI_LOGIN_FAILED";
    /// Reading or writing a local file failed.
    pub const LOCAL: &str = "CLI_LOCAL";
    /// A file could not be uploaded to the bucket, so nothing was saved.
    pub const UPLOAD: &str = "CLI_UPLOAD";
}

/// An error with a code and a Korean detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub code: String,
    pub detail: String,
}

impl Failure {
    pub fn new(code: &str, detail: impl Into<String>) -> Self {
        Failure {
            code: code.to_string(),
            detail: detail.into(),
        }
    }

    /// No credentials, or they no longer work.
    pub fn sign_in_first() -> Self {
        Failure::new(
            code::UNAUTHENTICATED,
            "로그인이 필요합니다. `aiku login`을 실행한 후 브라우저에서 연결을 승인하세요.",
        )
    }

    pub fn sign_in_again() -> Self {
        Failure::new(
            code::UNAUTHENTICATED,
            "로그인이 만료되었습니다. `aiku login`으로 재인증하세요.",
        )
    }

    pub fn network(err: impl fmt::Display) -> Self {
        Failure::new(
            code::NETWORK,
            format!("서버에 연결할 수 없습니다. 네트워크 연결 또는 AIKU_URL을 확인하세요. ({err})"),
        )
    }

    /// The request went out and its answer never came.
    pub fn unanswered(err: impl fmt::Display) -> Self {
        Failure::new(
            code::UNANSWERED,
            format!("서버의 응답을 받지 못했습니다. ({err})"),
        )
    }

    /// The server is there but could not answer now.
    pub fn unavailable(status: u16) -> Self {
        Failure::new(
            code::NETWORK,
            format!(
                "서버에서 일시적인 오류가 발생했습니다 (HTTP {status}). 잠시 후 다시 실행하세요."
            ),
        )
    }

    pub fn local(err: impl fmt::Display) -> Self {
        Failure::new(code::LOCAL, format!("파일을 처리할 수 없습니다: {err}"))
    }

    /// Reads `{ error: { code, detail } }`; anything else becomes a network failure with
    /// the HTTP status, so a proxy's HTML page never reaches the person as an answer.
    pub fn from_body(status: u16, body: &Value) -> Self {
        let error = body.get("error");
        let code = error.and_then(|e| e.get("code")).and_then(Value::as_str);
        let detail = error.and_then(|e| e.get("detail")).and_then(Value::as_str);
        match (code, detail) {
            (Some(code), Some(detail)) => Failure::new(code, detail),
            (Some(code), None) => {
                Failure::new(code, format!("서버가 오류를 반환했습니다 (HTTP {status})."))
            }
            _ if status == 401 => Failure::sign_in_again(),
            _ => Failure::new(
                code::NETWORK,
                format!("서버가 유효하지 않은 응답을 반환했습니다 (HTTP {status})."),
            ),
        }
    }

    /// The process exit code: distinct per kind so scripts can tell them apart.
    pub fn exit_code(&self) -> i32 {
        match self.code.as_str() {
            code::USAGE => 2,
            code::UNAUTHENTICATED | code::LOGIN_FAILED => 3,
            code::FORBIDDEN => 4,
            code::NOT_FOUND => 5,
            code::AMBIGUOUS => 6,
            code::INVALID_ARGS => 7,
            code::UNAVAILABLE | code::NETWORK | code::UNANSWERED | code::UPLOAD => 8,
            code::CANCELLED | code::CONFIRM_REQUIRED => 9,
            _ => 1,
        }
    }

    pub fn to_json(&self) -> Value {
        json!({ "error": { "code": self.code, "detail": self.detail } })
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.detail, self.code)
    }
}

impl std::error::Error for Failure {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_gateway_error_shape() {
        let body = json!({ "error": { "code": "OPS_FORBIDDEN", "detail": "권한이 없습니다." } });
        let failure = Failure::from_body(403, &body);
        assert_eq!(failure.code, code::FORBIDDEN);
        assert_eq!(failure.detail, "권한이 없습니다.");
        assert_eq!(failure.exit_code(), 4);
    }

    #[test]
    fn a_body_without_the_shape_is_a_network_failure() {
        let failure = Failure::from_body(502, &json!("bad gateway"));
        assert_eq!(failure.code, code::NETWORK);
        assert!(failure.detail.contains("502"));
    }

    #[test]
    fn no_answer_is_told_apart_from_no_connection() {
        let failure = Failure::unanswered("operation timed out");
        assert_eq!(failure.code, code::UNANSWERED);
        assert_eq!(failure.exit_code(), 8);
        assert!(failure.detail.contains("operation timed out"));
    }
}
