# Quiz 3 Walkthrough & Reference Guide

This guide breaks down how to approach Quiz 3 and provides "cheat sheet" patterns to memorize for Rust gRPC and Concurrency tasks.

---

## 🚀 Step-by-Step Implementation Guide

### 1. Defining the Shared State
In Rust, to share data between threads (like gRPC calls), you need two wrappers:
- **`Arc<T>` (Atomic Reference Counter):** Allows multiple "owners." Use this so the service and the main thread can both see the data.
- **`Mutex<T>` (Mutual Exclusion):** Allows "Interior Mutability." Use this so you can change the data even if you only have a reference to the Mutex.

**Pattern to use in `MyCounter`:**
```rust
pub struct MyCounter {
    value: Arc<Mutex<i32>>, // Wrap your data like this
}
```

### 2. Initializing in `main`
You must create the state once and "clone" the `Arc` to give it to the service. Cloning an `Arc` only increments the reference count; it does not copy the data.

```rust
let counter_state = Arc::new(Mutex::new(0)); // 1. Create
let service = MyCounter { value: counter_state.clone() }; // 2. Share
```

### 3. Implementing the Logic
Inside your `async` functions, you must:
1.  **Lock the Mutex:** This gives you a "Guard."
2.  **Handle Errors:** In Tonic, use `.map_err` to convert a poisoned lock into a gRPC `Status`.
3.  **Access/Modify:** Use the `*` operator to dereference the guard and get the value.

```rust
let mut val = self.value.lock().map_err(|_| Status::internal("Lock error"))?;
*val += amt; // Modify
let current = *val; // Read
```

---

## 🧠 Theory Cheatsheet (For Essays)

| Concept | Java Equivalent | Rust Reality |
| :--- | :--- | :--- |
| **`Arc<T>`** | Garbage Collection | Atomic Reference Counting (Compile-time tracked). |
| **`Mutex<T>`** | `synchronized` | Data-locking wrapper. You *must* lock to see data. |
| **`RwLock<T>`** | `ReadWriteLock` | Multiple readers OR one writer. Better for read-heavy tasks. |
| **`Send` Trait** | `Serializable` (ish) | Marker trait: "Safe to move this data to another thread." |
| **`Sync` Trait** | Thread-Safe Class | Marker trait: "Safe to share references to this across threads." |

### Memory Hook: "The Three S's of Rust Concurrency"
1.  **Shared:** Use `Arc` to share.
2.  **Safe:** Use `Mutex` to mutate safely.
3.  **Send:** Traits ensure the compiler checks your work.

---

## 🛠️ gRPC Quick-Reference

### The Boilerplate
Always include the proto in your `main.rs` or `lib.rs`:
```rust
pub mod counter {
    tonic::include_proto!("counter"); // "counter" matches the package name in .proto
}
```

### Common gRPC Return Types
- **Success:** `Ok(Response::new(YourMessage { field: val }))`
- **Error:** `Err(Status::invalid_argument("message"))`
- **Internal Error:** `Err(Status::internal("message"))`

---

## 💡 Pro-Tips for the Quiz
1.  **Don't overthink `unimplemented!()`:** If you see this in a skeleton, replace it with your logic.
2.  **Watch the `&self`:** In trait implementations, you are working with a reference. This is why `Arc` is required to move state into the service.
3.  **Imports Matter:** Ensure you have `use std::sync::{Arc, Mutex};` at the top.
4.  **The `?` Operator:** Use it after `.lock()...` to quickly return Errors if the lock fails.

---
*Reference this guide whenever you encounter a "Shared State" hurdle in Rust.*
