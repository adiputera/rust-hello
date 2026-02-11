// =============================================================================
// main.rs — Application entry point and router setup
// =============================================================================
// RUST CONCEPT: Module declarations
//
// In Java, the compiler finds classes by their package/folder structure
// automatically. In Rust, you must explicitly declare modules with `mod`.
//
// `mod model;` tells the compiler: "look for src/model.rs and include it."
// This is like Java's `import com.example.model.*;` but more explicit.
// =============================================================================
mod error;
mod handler;
mod model;

use std::collections::HashMap;
use std::sync::Arc;

use axum::routing::{delete, get, post};
use axum::Router;
use tokio::sync::Mutex;

use handler::GreetingStore;

// =============================================================================
// RUST CONCEPT: #[tokio::main] — the async runtime
//
// Java equivalent (conceptually):
//   public static void main(String[] args) {
//       var executor = Executors.newVirtualThreadPerTaskExecutor();
//       executor.submit(() -> asyncMain()).get();
//   }
//
// Rust doesn't have a built-in async runtime (unlike Java's virtual threads).
// `tokio` is the most popular runtime. The `#[tokio::main]` macro transforms
// our async main() into a regular main() that starts the tokio runtime.
//
// `async fn` = this function can use `.await` (like Java's CompletableFuture)
// =============================================================================
#[tokio::main]
async fn main() {
    // RUST CONCEPT: Arc<Mutex<T>> — shared mutable state
    //
    // Java equivalent:
    //   var store = new ConcurrentHashMap<UUID, Greeting>();
    //
    // In Rust, we need to be explicit about thread safety:
    //   - Arc = atomic reference counting (shared ownership across threads)
    //   - Mutex = mutual exclusion (only one thread can write at a time)
    //   - HashMap = the actual data store
    //
    // The Rust compiler REFUSES to compile if you try to share data across
    // threads without proper synchronization. In Java, you'd get a runtime
    // `ConcurrentModificationException` (or worse — silent data corruption).
    let store: GreetingStore = Arc::new(Mutex::new(HashMap::new()));

    // RUST CONCEPT: Router setup (like Spring's @RequestMapping)
    //
    // Java Spring equivalent:
    //   @RestController
    //   @RequestMapping("/greetings")
    //   public class GreetingController { ... }
    //
    // axum uses a builder pattern to define routes. `.with_state()` injects
    // the store into all handlers (like Spring's dependency injection).
    let app = Router::new()
        .route("/greetings", get(handler::list_greetings))
        .route("/greetings", post(handler::create_greeting))
        .route("/greetings/{id}", get(handler::get_greeting))
        .route("/greetings/{id}", delete(handler::delete_greeting))
        .with_state(store);

    // Bind and serve
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap(); // RUST CONCEPT: `unwrap()` panics on Err — like an uncaught exception.
                    // Fine for startup code; use proper error handling in production.

    println!("Server running on http://localhost:3000");
    println!();
    println!("Try these commands:");
    println!("  curl -X POST http://localhost:3000/greetings -H 'Content-Type: application/json' -d '{{\"name\":\"Alice\"}}'");
    println!("  curl http://localhost:3000/greetings");
    println!("  curl http://localhost:3000/greetings/<id>");
    println!("  curl -X DELETE http://localhost:3000/greetings/<id>");

    axum::serve(listener, app).await.unwrap();
}
