// =============================================================================
// model.rs — Data structures for our Greeting service
// =============================================================================
// RUST CONCEPT: Module system
// In Java, every file is a class inside a package. In Rust, each file is a
// "module". We declare this module in main.rs with `mod model;` — similar to
// how Java's package system works, but more explicit.
// =============================================================================

use serde::{Deserialize, Serialize};
use uuid::Uuid;

// =============================================================================
// RUST CONCEPT: Derive macros (like Lombok annotations in Java)
//
// Java equivalent with Lombok:
//   @Data @Builder
//   public class Greeting {
//       private UUID id;
//       private String name;
//       private String message;
//   }
//
// In Rust, `#[derive(...)]` auto-generates trait implementations:
//   - Serialize/Deserialize = Jackson's @JsonSerialize/@JsonDeserialize
//   - Clone = like implementing Cloneable
//   - Debug = like overriding toString() for debug output
// =============================================================================
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Greeting {
    pub id: Uuid,
    pub name: String,
    pub message: String,
}

// =============================================================================
// RUST CONCEPT: Structs for request bodies
//
// Java equivalent:
//   public record CreateGreetingRequest(String name) {}
//
// Note: This struct does NOT have `id` or `message` — the server generates those.
// Serde will reject any JSON that doesn't match this shape (like @Valid in Java).
// =============================================================================
#[derive(Debug, Deserialize)]
pub struct CreateGreetingRequest {
    pub name: String,
}

// =============================================================================
// RUST CONCEPT: `impl` blocks — separating data from behavior
//
// In Java, methods live inside the class. In Rust, data (struct) and behavior
// (impl) are separate. This is a key design difference:
//   - Java:  class Greeting { String name; String greet() { ... } }
//   - Rust:  struct Greeting { name: String }
//            impl Greeting { fn greet(&self) -> String { ... } }
//
// Why? Because you can add `impl` blocks in different files, and even implement
// behavior for types you didn't define (via Traits). Java can't do this.
// =============================================================================
impl Greeting {
    // RUST CONCEPT: `String` vs `&str` (no equivalent in Java)
    //
    // Java has one `String` type. Rust has two:
    //   - `String` = owned, heap-allocated, growable (like Java's String)
    //   - `&str`   = borrowed reference to string data (like a read-only view)
    //
    // Rule of thumb:
    //   - Use `&str` for function parameters (borrowing — just reading)
    //   - Use `String` for struct fields (owning — storing data)
    //
    // `.to_string()` converts &str → String (copies the data).
    pub fn new(name: &str) -> Self {
        // RUST CONCEPT: No `new` keyword!
        // In Java:  new Greeting(name)
        // In Rust:  Greeting { field: value }
        //
        // `Self` is an alias for the type being implemented (Greeting here).
        // It's like `this.getClass()` but at compile time.
        Greeting {
            id: Uuid::new_v4(),
            name: name.to_string(),
            message: format!("Hello, {}! Welcome to Rust!", name),
        }
    }
}

// =============================================================================
// RUST CONCEPT: Enums with data (like Java sealed interfaces + records)
//
// Java 17+ equivalent:
//   sealed interface ApiResponse permits Success, NotFound, Error {
//       record Success(Object data) implements ApiResponse {}
//       record NotFound(String message) implements ApiResponse {}
//       record Error(String message) implements ApiResponse {}
//   }
//
// Rust enums can hold different data in each variant — much more concise!
// We use Serialize so we can return these as JSON responses.
// =============================================================================
#[derive(Debug, Serialize)]
#[serde(tag = "status", content = "data")]
#[allow(dead_code)] // Some variants exist for demonstration purposes
pub enum ApiResponse {
    // Each variant can hold different types of data
    Success(serde_json::Value),
    NotFound { message: String },
    Error { message: String },
}
