// =============================================================================
// handler.rs — HTTP request handlers (like Spring @RestController methods)
// =============================================================================

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::error::AppError;
use crate::model::{ApiResponse, CreateGreetingRequest, Greeting};

// =============================================================================
// RUST CONCEPT: Type aliases for readability
//
// `Arc<Mutex<HashMap<Uuid, Greeting>>>` is a mouthful! Type aliases make it
// easier to read. No runtime cost — it's purely a compile-time convenience.
//
// Java equivalent:
//   typedef ConcurrentHashMap<UUID, Greeting> GreetingStore; // (Java doesn't have typedef)
//
// RUST CONCEPT: Arc<Mutex<T>> — shared mutable state across threads
//
// In Java, you'd use `ConcurrentHashMap` or `synchronized` blocks.
// In Rust, the type system ENFORCES thread safety:
//
//   - `Arc` (Atomic Reference Count) = shared ownership across threads
//     Like Java's `AtomicReference<T>` — multiple threads can hold a reference.
//
//   - `Mutex` = mutual exclusion lock, ensures only one thread writes at a time
//     Like Java's `synchronized` keyword or `ReentrantLock`.
//
//   - Together: `Arc<Mutex<T>>` = "multiple threads can access this data, but
//     only one at a time can modify it."
//
// The key difference from Java: if you forget Arc or Mutex, Rust WON'T COMPILE.
// In Java, forgetting `synchronized` compiles fine but causes race conditions.
//
// We use tokio::sync::Mutex instead of std::sync::Mutex because our handlers
// are async. std::sync::Mutex would block the async runtime's thread.
// =============================================================================
pub type GreetingStore = Arc<Mutex<HashMap<Uuid, Greeting>>>;

// =============================================================================
// GET /greetings — List all greetings
//
// Java Spring equivalent:
//   @GetMapping("/greetings")
//   public ResponseEntity<ApiResponse> listAll() { ... }
//
// RUST CONCEPT: `State` extractor
// axum's `State` is like Spring's `@Autowired` — it injects shared application
// state into the handler. The difference: Rust's is type-safe at compile time.
// =============================================================================
pub async fn list_greetings(
    State(store): State<GreetingStore>,
) -> Json<ApiResponse> {
    // RUST CONCEPT: Locking a Mutex
    //
    // `.lock().await` acquires the lock asynchronously. When the `guard` goes
    // out of scope (at the end of this block or function), the lock is
    // automatically released. No need for try-finally like in Java!
    //
    // This is part of Rust's RAII pattern (Resource Acquisition Is Initialization):
    // resources are cleaned up when their owner goes out of scope.
    let store = store.lock().await;

    // RUST CONCEPT: Iterators and collect (like Java Streams)
    //
    // Java equivalent:
    //   store.values().stream().collect(Collectors.toList())
    //
    // `.values()` = get all values from the HashMap
    // `.cloned()` = clone each Greeting (because we're borrowing from the mutex)
    // `.collect::<Vec<_>>()` = collect into a Vec (like ArrayList)
    //
    // The `::<Vec<_>>` is a "turbofish" — it tells Rust what type to collect into.
    // The `_` means "figure out the element type for me".
    let greetings: Vec<Greeting> = store.values().cloned().collect();

    // RUST CONCEPT: serde_json::json! macro
    // Creates a JSON value inline — like writing raw JSON but type-checked.
    Json(ApiResponse::Success(serde_json::json!(greetings)))
}

// =============================================================================
// GET /greetings/:id — Get a single greeting
//
// RUST CONCEPT: `Result<T, E>` return type (no exceptions!)
//
// Java equivalent:
//   @GetMapping("/greetings/{id}")
//   public Greeting getById(@PathVariable UUID id) {
//       return store.get(id)
//           .orElseThrow(() -> new NotFoundException("..."));
//   }
//
// In Rust, we return `Result<success_type, error_type>`.
// axum knows how to convert both Ok and Err into HTTP responses because
// we implemented `IntoResponse` for our `AppError` type.
// =============================================================================
pub async fn get_greeting(
    State(store): State<GreetingStore>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse>, AppError> {
    let store = store.lock().await;

    // RUST CONCEPT: Option<T> — Rust's replacement for null
    //
    // Java equivalent:
    //   Optional<Greeting> result = Optional.ofNullable(store.get(id));
    //
    // HashMap.get() returns Option<&Greeting>:
    //   - Some(&greeting) if the key exists (like Optional.of(value))
    //   - None if the key doesn't exist (like Optional.empty())
    //
    // Unlike Java where any reference can be null, Rust's type system guarantees
    // that only Option<T> types can be "absent". If a function returns `Greeting`
    // (not Option<Greeting>), it WILL have a value. No NullPointerException!

    // RUST CONCEPT: Pattern matching with `match`
    //
    // Java equivalent:
    //   return switch (store.get(id)) {
    //       case Optional.of(var g) -> ResponseEntity.ok(g);
    //       case Optional.empty()   -> throw new NotFoundException("...");
    //   };
    //
    // `match` is exhaustive — the compiler checks we handle both Some and None.
    match store.get(&id) {
        Some(greeting) => {
            Ok(Json(ApiResponse::Success(serde_json::json!(greeting))))
        }
        None => {
            // RUST CONCEPT: The `Err()` variant
            // Instead of throwing an exception, we return an Err value.
            // axum will use our IntoResponse implementation to convert it.
            Err(AppError::NotFound(format!("Greeting with id {} not found", id)))
        }
    }
}

// =============================================================================
// POST /greetings — Create a new greeting
//
// RUST CONCEPT: The `?` operator — error propagation without try/catch
//
// Java equivalent:
//   @PostMapping("/greetings")
//   public Greeting create(@RequestBody @Valid CreateGreetingRequest req) { ... }
//
// axum's `Json` extractor automatically deserializes the request body.
// If deserialization fails, axum returns 422 Unprocessable Entity.
// =============================================================================
pub async fn create_greeting(
    State(store): State<GreetingStore>,
    Json(request): Json<CreateGreetingRequest>,
) -> Result<Json<ApiResponse>, AppError> {
    // Validate input
    if request.name.trim().is_empty() {
        // RUST CONCEPT: Early return with `?` operator
        //
        // The `?` at the end of an expression means:
        //   - If it's Ok(value), unwrap and continue
        //   - If it's Err(e), return early with that error
        //
        // Here we return the error directly since we're already constructing it.
        // In more complex code, `?` saves you from nested if-else chains.
        //
        // Java equivalent:
        //   if (name.isBlank()) throw new BadRequestException("...");
        return Err(AppError::BadRequest("Name cannot be empty".to_string()));
    }

    // RUST CONCEPT: Ownership — the greeting is MOVED into the HashMap
    //
    // In Java, `store.put(id, greeting)` copies a reference. Both `greeting`
    // and the map point to the same object on the heap.
    //
    // In Rust, `store.insert(id, greeting)` MOVES the greeting into the map.
    // After this, the variable `greeting` is no longer usable! The HashMap
    // now OWNS the data. This prevents dangling references and data races.
    //
    // That's why we `.clone()` below — we want to keep a copy for the response.
    let greeting = Greeting::new(&request.name);
    let response_greeting = greeting.clone(); // Clone before moving into store

    let mut store = store.lock().await;
    store.insert(greeting.id, greeting); // `greeting` is MOVED here — can't use it after this

    Ok(Json(ApiResponse::Success(serde_json::json!(response_greeting))))
}

// =============================================================================
// DELETE /greetings/:id — Delete a greeting
// =============================================================================
pub async fn delete_greeting(
    State(store): State<GreetingStore>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse>, AppError> {
    let mut store = store.lock().await;

    // RUST CONCEPT: `Option` with match — handling presence/absence
    //
    // HashMap.remove() returns Option<Greeting>:
    //   - Some(greeting) = the item was found and removed
    //   - None = the item didn't exist
    //
    // No null checks needed — the compiler enforces handling both cases.
    match store.remove(&id) {
        Some(greeting) => {
            Ok(Json(ApiResponse::Success(serde_json::json!({
                "message": format!("Deleted greeting for {}", greeting.name),
                "deleted": greeting,
            }))))
        }
        None => Err(AppError::NotFound(format!(
            "Greeting with id {} not found",
            id
        ))),
    }
}
