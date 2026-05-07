Part A: Programming (70%) - The "Shared Counter"
  Implement the CounterService in src/main.rs. You must use Arc<Mutex<i32>> to manage the shared state across asynchronous gRPC calls. Ensure
  that the counter is incremented correctly and that the get_total RPC returns the current value.

  Part B: Essay (30%) - Profiling and Ownership
  Answer these in a new file named ESSAY.md:

   1. Contention & Safety: Explain how Rust’s ownership model and Send/Sync traits prevent race conditions at compile-time, and why you still
      need a Mutex in the gRPC task.
   2. Throughput vs. Latency: If a Profiler shows your gRPC server is spending 80% of its time "Waiting," how would you use RwLock (from Module
      5) to improve performance for a read-heavy service?
   3. The Cost of Synchronization: Compare Arc<Mutex<T>> to Java’s synchronized objects. How does Rust's "Zero-Cost Abstractions" principle
      relate to the profiling metrics typically seen in Java?

  ---

  Student Reference Index
   * gRPC Implementation: Refer to Module 8, Steps 15-16.
   * Shared State logic: Refer to Module 5, "Reflection Subscriber-1" regarding Mutex/RwLock.
   * Arc & Ownership: Refer to Module 6, "Milestone 5" for multi-threading concepts.

  You may now begin. Good luck!