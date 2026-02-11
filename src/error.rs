// =============================================================================
// error.rs — Custom error handling
// =============================================================================
// RUST CONCEPT: No exceptions! Errors are values.
//
// In Java, you throw exceptions and catch them:
//   try { ... } catch (NotFoundException e) { ... }
//
// In Rust, functions return Result<T, E> where E is the error type.
// This makes error handling explicit — you can't accidentally forget to handle
// an error, because the compiler forces you to deal with it.
// =============================================================================

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;

// =============================================================================
// RUST CONCEPT: Custom error enum
//
// Java equivalent:
//   public abstract class AppException extends RuntimeException { ... }
//   public class NotFoundException extends AppException { ... }
//   public class BadRequest extends AppException { ... }
//
// Rust uses enums instead of exception hierarchies.
// Each variant is like a different exception subclass.
// =============================================================================
#[derive(Debug)]
pub enum AppError {
    NotFound(String),
    BadRequest(String),
}

// =============================================================================
// RUST CONCEPT: Traits (like Java interfaces, but more powerful)
//
// Java equivalent:
//   public interface IntoResponse {
//       Response toResponse();
//   }
//
// Key difference: In Java, the class must implement the interface at definition
// time. In Rust, you can implement a trait for ANY type, even types you didn't
// write! This is called "retroactive implementation" and is impossible in Java.
//
// Here we implement axum's `IntoResponse` trait for our `AppError` enum.
// This tells axum how to convert our errors into HTTP responses.
// =============================================================================
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // RUST CONCEPT: Pattern matching (like Java switch expressions, but exhaustive)
        //
        // Java 21 equivalent:
        //   return switch (this) {
        //       case NotFound(var msg) -> ...;
        //       case BadRequest(var msg) -> ...;
        //   };
        //
        // Key difference: Rust's `match` is EXHAUSTIVE — the compiler ensures
        // you handle every possible variant. If you add a new variant to the
        // enum, every `match` that doesn't handle it becomes a compile error.
        // In Java, the compiler only enforces this for sealed types in switch.
        let (status, message) = match self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
        };

        // Build a JSON error response
        let body = serde_json::json!({
            "status": "error",
            "message": message,
        });

        (status, Json(body)).into_response()
    }
}

// =============================================================================
// RUST CONCEPT: Display trait (like Java's toString())
//
// Java equivalent:
//   @Override
//   public String toString() { return ...; }
//
// The `Display` trait is used for user-facing output (println!, format!).
// `Debug` (which we derived above) is for developer-facing output ({:?}).
// Java combines both into toString().
// =============================================================================
impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::NotFound(msg) => write!(f, "Not found: {}", msg),
            AppError::BadRequest(msg) => write!(f, "Bad request: {}", msg),
        }
    }
}
