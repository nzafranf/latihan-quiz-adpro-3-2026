# Tutorial - Rust gRPC[cite: 1]

1. Create a new rust project using cargo, use the command:[cite: 1]
`cargo new grpc-tutorial`[cite: 1]

2. Add 4 dependencies and 1 build dependency to Cargo.toml for the needs of the gRPC client and server. The 4 dependencies are tonic, prost, tokio and tokio stream.[cite: 1]

---
**Cargo.toml**[cite: 1]
```toml
[package]
name = "grpc-tutorial"
version = "0.1.0"
edition = "2021"

# See more keys and their definitions at https://doc.rust-lang.org/cargo

[dependencies]
tonic = "0.7"
prost = "0.10"
tokio = { version = "1", features = ["full"] }
tokio-stream = "0.1"

[build-dependencies]
tonic-build = "0.7"
```
[cite: 1]

---

*   **Tonic** is a gRPC framework written using Rust. Tonic is built on top of Hyper (HTTP library) and Tower (middleware library), leveraging Rust's modern async/await features to create efficient and expressive RPC handling.[cite: 1]
*   **Prost** is an encoder and decoder library for Protobuf written in Rust. This converts .proto files (Protobuf definitions) into Rust code that can be used for data serialization and deserialization.[cite: 1]
*   **Tokio** is a comprehensive asynchronous runtime for Rust, enabling non-blocking, event-driven development of high-scale applications. Tokio leverages the Rust futures and tasks ecosystem to run multiple tasks simultaneously with low overhead.[cite: 1]
*   **Tokio-Stream** is part of the Tokio ecosystem that provides abstractions for working with streams in an asynchronous context. This library allows the development of code that can handle continuously arriving data streams (such as web sockets, or data streams from databases).[cite: 1]
*   **Tonic build** is a tool used to generate the Rust code required to process RPC (Remote Procedure Call) calls using gRPC (Google Remote Procedure Call) in Rust. This is especially useful for building gRPC servers and clients in Rust.[cite: 1]

3. Create a proto folder and services.proto file in that folder[cite: 1]
```text
grpc-tutorial
 └─ proto
     └─ services.proto
```
[cite: 1]

There are several data transmission mechanisms that can be carried out by gRPC: unary, client streaming, server streaming and bi-directional streaming..[cite: 1]

**Unary**, Unary gRPC is a type of communication protocol that allows client-server interactions where the client sends a single request to the server and gets a single response back. This means that the client sends one piece of data to the server and waits for a response.[cite: 1]
For example, if you want to fetch a single item from a database, authenticate a user, or perform a calculation and obtain the result, unary gRPC can be a good choice.[cite: 1]

**Server Streaming**, Server streaming gRPC is a communication protocol that allows the server to send a stream of responses to the client. This pattern is useful in scenarios where the server needs to push a large amount of data or a continuous stream of updates to the client.[cite: 1]
For example, it can be used for real-time updates like stock market prices, weather updates, news feeds, or even sending a large file in chunks.[cite: 1]

**Client streaming**, Client streaming gRPC is a communication pattern in which the client sends multiple messages to the server using a single gRPC connection. It allows the client to initiate a stream of data and send chunks of information to the server, which processes the data and responds accordingly. One common use case for Client streaming gRPC is when the client needs to send a large amount of data in small chunks to the server. It can be useful in scenarios where the client is continuously generating or collecting data that needs to be processed or analyzed on the server side.[cite: 1]

**Bidirectional streaming** gRPC is a communication pattern in which both the client and server can send multiple messages to each other in a continuous stream. It allows real-time, two-way communication between the client and server. This pattern is commonly used in scenarios where there is a need for ongoing, interactive communication. For example, in a chat application, bidirectional streaming gRPC can be used to send and receive messages in real-time between the client and server. It can also be used for real-time analytics, where data is continuously sent from server to client and vice versa.[cite: 1]

In this tutorial, we will simulate unary data transmission mechanism, server streaming, and bi-directional streaming using gRPC. For this purpose, we will create 3 services in the protobuf file:[cite: 1]
*   **PaymentService**: The client will make a single request for payment submission, and the server will provide a single response for that payment (unary).[cite: 1]
*   **TransactionService**: The client will make a single request to retrieve transaction history data, and since transaction history data is considered as large data, the server will split the response into multiple transmissions (server streaming).[cite: 1]
*   **ChatService**: The client and server will engage in interactive communication to conduct a conversation (bi-directional streaming).[cite: 1]

4. Create 3 services in the protobuf file (services.proto)[cite: 1]
```protobuf
syntax = "proto3";

package services;

// Service for processing payments
service PaymentService {
  rpc ProcessPayment (PaymentRequest) returns (PaymentResponse);
}

// Service for checking transaction history
service TransactionService {
  rpc GetTransactionHistory(TransactionRequest) returns (stream TransactionResponse);
}

// Service for chatting with a customer service bot
service ChatService {
  rpc Chat(stream ChatMessage) returns (stream ChatMessage);
}
```
[cite: 1]

5. Still in the same file, define each request and response parameter for the services[cite: 1]
```protobuf
message PaymentRequest {
  string user_id = 1;
  double amount = 2;
}

message PaymentResponse {
  bool success = 1;
}

message TransactionRequest {
  string user_id = 1;
}

message TransactionResponse {
  string transaction_id = 1;
  string status = 2;
  double amount = 3;
  string timestamp = 4;
}

message ChatMessage {
  string user_id = 1;
  string message = 2;
}
```
[cite: 1]

6. Create grpc\_server.rs and grpc\_client.rs files in /src to implement the 3 services above.[cite: 1]

7. Create build.rs file to put the protobuf file build configuration[cite: 1]

8. Write a protobuf build configuration in the build.rs file[cite: 1]
```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_build::configure()
        .build_server(true)
        .compile(
            &["proto/services.proto"], // Path to your proto file
            &["proto"],                // Directory where the proto file is located
        )?;
    Ok(())
}
```
[cite: 1]

9. Commit your changes to Git with the message: "Create base skeleton of Rust gRPC."[cite: 1]

### Payment Service Implementation (Unary)[cite: 1]

10. We will start by implementing the payment service in grpc\_server.rs first[cite: 1]

11. Import the tonic package[cite: 1]
`use tonic::{transport::Server, Request, Response, Status};`[cite: 1]

12. Defines a Rust module named services which is made public, allowing it to be accessible from outside the crate where it is defined. Within this module, the `tonic::include_proto!("services")` macro is used. This macro automatically generates Rust code from gRPC protocol definitions contained in a proto file specified by the argument "services". Essentially, this setup integrates gRPC service definitions with Rust code, enabling the implementation of the defined services and their methods using tonic. This approach simplifies the development of networked applications by auto-generating necessary boilerplate code for communication over gRPC.[cite: 1]
```rust
pub mod services {
    tonic::include_proto!("services");
}
```
[cite: 1]

13. Use the services needed for the payment service[cite: 1]
`use services::{payment_service_server::{PaymentService, PaymentServiceServer}, PaymentRequest, PaymentResponse};`[cite: 1]

14. Define the Struct[cite: 1]
```rust
#[derive(Default)]
pub struct MyPaymentService {}
```
[cite: 1]

15. Implement the service trait. You must ensure that MyPaymentService conforms to the PaymentService trait generated by tonic from your proto definitions. This involves implementing each RPC method declared in the proto file.[cite: 1]
```rust
#[tonic::async_trait]
impl PaymentService for MyPaymentService {
    async fn process_payment(
        &self,
        request: Request<PaymentRequest>,
    ) -> Result<Response<PaymentResponse>, Status> {
        println!("Received payment request: {:?}", request);
        
        // Process the request and return a response
        // This example immediately returns a successful result for demonstration purposes
        Ok(Response::new(PaymentResponse { success: true }))
    }
}
```
[cite: 1]

16. Still in grpc\_server.rs, Implement PaymentService in main function, define the port and start the server[cite: 1]
```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;
    let payment_service = MyPaymentService::default();

    Server::builder()
        .add_service(PaymentServiceServer::new(payment_service))
        .serve(addr)
        .await?;

    Ok(())
}
```
[cite: 1]

17. Code on the server is complete, we move on to the grpc\_client.rs file[cite: 1]

18. Set up the proto definitions[cite: 1]
```rust
pub mod services {
    tonic::include_proto!("services");
}
```
[cite: 1]

19. Import necessary modules[cite: 1]
`use services::{payment_service_client::PaymentServiceClient, PaymentRequest};`[cite: 1]

20. Create the main Function and Initialize the Client[cite: 1]
```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = PaymentServiceClient::connect("http://[::1]:50051").await?;
```
[cite: 1]

21. Create and send the request[cite: 1]
```rust
    let request = tonic::Request::new(PaymentRequest {
        user_id: "user_123".to_string(),
        amount: 100.0,
    });

    let response = client.process_payment(request).await?;
    println!("RESPONSE={:?}", response.into_inner());

    Ok(())
}
```
[cite: 1]
*   Construct a payment request using the PaymentRequest struct. This struct should match the proto definition and include all necessary fields[cite: 1]
*   Send the payment request to the server using the process\_payment method of the client. Handle the response asynchronously[cite: 1]
*   The process\_payment method sends the PaymentRequest to the server and awaits a PaymentResponse. The response is unwrapped and printed to the console. The into\_inner() method is used to extract the actual response from the tonic's wrapper.[cite: 1]
*   The function signature `Result<(), Box<dyn std::error::Error>>` indicates that the function will return a result that, on error, boxes any error implementing the Error trait, providing flexibility in error handling.[cite: 1]

22. Create binary profile for grpc\_server.rs and grpc\_client.rs in Cargo.toml[cite: 1]
```toml
[[bin]]
name = "grpc-server"
path = "src/grpc_server.rs"

[[bin]]
name = "grpc-client"
path = "src/grpc_client.rs"
```
[cite: 1]

23. Run gRPC server for test the payment service with command:[cite: 1]
`cargo run --bin grpc-server`[cite: 1]

24. Run gRPC client for test the payment service with command:[cite: 1]
`cargo run --bin grpc-client`[cite: 1]

25. Commit your changes to Git with the message: "Payment Service Implementation"[cite: 1]

### Transaction Service Implementation (Server Streaming)[cite: 1]

26. Next, we will implement Transaction Service, we will start from the grpc\_server.rs file first[cite: 1]

27. Use necessary library[cite: 1]
```rust
use tonic::{transport::Server, Request, Response, Status};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tokio::sync::mpsc::{Receiver, Sender};
```
[cite: 1]

28. Use necessary services[cite: 1]
```rust
use services::{
    payment_service_server::{PaymentService, PaymentServiceServer}, PaymentRequest, PaymentResponse,
    transaction_service_server::{TransactionService, TransactionServiceServer}, TransactionRequest, TransactionResponse
};
```
[cite: 1]

29. Define a struct that will serve as the service implementation[cite: 1]
```rust
#[derive(Default)]
pub struct MyTransactionService {}
```
[cite: 1]
Here, MyTransactionService is a simple Rust struct with a Default derive. The Default trait provides a default instance of this struct, which is useful when initializing the service without requiring any special configuration.[cite: 1]

30. Implement the TransactionService trait for MyTransactionService. This trait will be generated from the proto file, which should define the gRPC service and the methods it supports. In this case, the method is get\_transaction\_history.[cite: 1]
```rust
#[tonic::async_trait]
impl TransactionService for MyTransactionService {
    type GetTransactionHistoryStream = ReceiverStream<Result<TransactionResponse, Status>>;

    async fn get_transaction_history(
        &self,
        request: Request<TransactionRequest>,
    ) -> Result<Response<Self::GetTransactionHistoryStream>, Status> {
        println!("Received transaction history request: {:?}", request);

        let (tx, rx): (Sender<Result<TransactionResponse, Status>>, Receiver<Result<TransactionResponse, Status>>) = mpsc::channel(4);

        tokio::spawn(async move {
            for i in 0..30 { // Simulate sending 30 transaction records
                if tx.send(Ok(TransactionResponse {
                    transaction_id: format!("trans_{}", i),
                    status: "Completed".to_string(),
                    amount: 100.0,
                    timestamp: "2022-01-01T12:00:00Z".to_string(),
                })).await.is_err() {
                    break;
                }
                if i % 10 == 9 {
                    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                }
            }
        });

        Ok(Response::new(ReceiverStream::new(rx)))
    }
}
```
[cite: 1]
*   **Method Signature**: The get\_transaction\_history method is an asynchronous function that takes a Request<TransactionRequest> and returns a Result containing either a Response of a ReceiverStream or a Status error.[cite: 1]
*   **Request Handling**: The method begins by logging the incoming request. This is crucial for debugging and ensuring that the service receives requests correctly.[cite: 1]
*   **Channel Setup**: It sets up a channel using tokio::sync::mpsc with a buffer size of 4. This channel is used to send transaction responses from a producer task (inside the same function) to the consumer/client (gRPC framework that sends these responses to the client).[cite: 1]
*   **Stream Generation**:
    *   A new task is spawned to simulate the generation of transaction records. This is done to mimic a real-world scenario where transaction records might be fetched from a database or another service.[cite: 1]
    *   The loop within the task iterates 30 times to simulate sending 30 transaction records. Each record is sent through the channel, and every tenth record, a sleep is induced to simulate processing delay with server streaming mechanism.[cite: 1]
*   **Stream Handling**: The ReceiverStream is a utility from tokio\_stream::wrappers that converts a tokio receiver into a stream that tonic can work with. This stream is then wrapped in a Response and returned.[cite: 1]

31. Still in grpc\_server.rs, Implement TransactionService in main function.[cite: 1]
```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;
    let payment_service = MyPaymentService::default();
    let transaction_service = MyTransactionService::default();

    Server::builder()
        .add_service(PaymentServiceServer::new(payment_service))
        .add_service(TransactionServiceServer::new(transaction_service))
        .serve(addr)
        .await?;

    Ok(())
}
```
[cite: 1]

32. Code on the server is complete, we move on to the grpc\_client.rs file[cite: 1]

33. Import necessary modules[cite: 1]
```rust
use services::{
    payment_service_client::PaymentServiceClient, PaymentRequest,
    transaction_service_client::TransactionServiceClient, TransactionRequest
};
```
[cite: 1]

34. Initialize the client, initialize the request and execute get\_transaction\_history[cite: 1]
```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = PaymentServiceClient::connect("http://[::1]:50051").await?;
    let request = tonic::Request::new(PaymentRequest {
        user_id: "user_123".to_string(),
        amount: 100.0,
    });

    let response = client.process_payment(request).await?;
    println!("RESPONSE={:?}", response.into_inner());

    let mut transaction_client = TransactionServiceClient::connect("http://[::1]:50051").await?;
    let request = tonic::Request::new(TransactionRequest {
        user_id: "user_123".to_string(),
    });

    let mut stream = transaction_client.get_transaction_history(request).await?.into_inner();
    while let Some(transaction) = stream.message().await? {
        println!("Transaction: {:?}", transaction);
    }

    Ok(())
}
```
[cite: 1]
*   **Create Client Connection**: `TransactionServiceClient::connect("[http://[::1]:50051](http://[::1]:50051)").await?;` creates a client for the TransactionService and attempts to connect to the service running on localhost ([::1]) at port 50051. The await keyword is used to asynchronously wait for the connection to be established, and the ? operator propagates any errors that might occur during the connection process.[cite: 1]
*   **Create and Send Request**: `tonic::Request::new(TransactionRequest { user_id: "user_123".to_string(), });` constructs a new request for transaction history. This request includes a TransactionRequest object containing the user ID "user_123".[cite: 1]
*   **Receive and Process Stream**: `transaction_client.get_transaction_history(request).await?.into_inner();` sends the transaction history request to the server and awaits the streaming response. The into\_inner() method extracts the actual stream from the response wrapper.[cite: 1]
*   `while let Some(transaction) = stream.message().await? { println!("Transaction: {:?}", transaction); }` iteratively retrieves messages from the stream. Each message represents a transaction record. It uses await to asynchronously wait for each message, and if a message is received, it prints the transaction details. The loop continues until there are no more messages in the stream (i.e., the stream is exhausted).[cite: 1]

35. Run gRPC server for test the transaction service with command `cargo run --bin grpc-server`[cite: 1]

36. Run gRPC client for test the transaction service with command `cargo run --bin grpc-client`[cite: 1]

37. Commit your changes to Git with the message: "Transaction Service Implementation"[cite: 1]

### Chat Service Implementation (Bi-Directional Streaming)[cite: 1]

38. Next, we will implement the Chat Service, we will start from the grpc\_server.rs file first[cite: 1]

39. No new libraries need to be added to grpc\_server.rs[cite: 1]

40. Add necessary modules[cite: 1]
```rust
use services::{
    payment_service_server::{PaymentService, PaymentServiceServer}, PaymentRequest, PaymentResponse,
    transaction_service_server::{TransactionService, TransactionServiceServer}, TransactionRequest, TransactionResponse,
    chat_service_server::{ChatService, ChatServiceServer}, ChatMessage
};
```
[cite: 1]

41. Define a struct that will serve as the service implementation[cite: 1]
```rust
#[derive(Default)]
pub struct MyChatService {}
```
[cite: 1]

42. Service trait implementation[cite: 1]
```rust
#[tonic::async_trait]
impl ChatService for MyChatService {
    type ChatStream = ReceiverStream<Result<ChatMessage, Status>>;

    async fn chat(
        &self,
        request: Request<tonic::Streaming<ChatMessage>>,
    ) -> Result<Response<Self::ChatStream>, Status> {
        let mut stream = request.into_inner();
        let (tx, rx) = mpsc::channel(10);

        tokio::spawn(async move {
            while let Some(message) = stream.message().await.unwrap_or_else(|_| None) {
                println!("Received message: {:?}", message);

                let reply = ChatMessage {
                    user_id: message.user_id.clone(),
                    message: format!("Terima kasih telah melakukan chat kepada CS virtual. Pesan anda akan dibalas pada jam kerja. pesan anda: {}", message.message),
                };

                tx.send(Ok(reply)).await.unwrap_or_else(|_| {});
            }
        });

        Ok(Response::new(ReceiverStream::new(rx)))
    }
}
```
[cite: 1]
**Streaming Request and Response**[cite: 1]
*   **Request Handling**: The method signature `async fn chat` indicates it's an asynchronous function, essential for handling potentially long-lived communication in a chat session. The input request wraps a streaming object, `tonic::Streaming<ChatMessage>`, allowing the server to asynchronously receive messages sent by the client over time.[cite: 1]
*   **Extracting the Stream**: `let mut stream = request.into_inner();` converts the request into its inner streaming component, enabling the server to iterate over incoming messages as they arrive.[cite: 1]

**Channel Setup for Responses**[cite: 1]
*   **Creating a Channel**: `let (tx, rx) = mpsc::channel(10);` sets up a multi-producer, single-consumer (MPSC) channel with a buffer size of 10. This channel is used to send responses back to the client. The choice of 10 as the buffer size is arbitrary but should be optimized based on expected traffic and performance testing.[cite: 1]

**Processing Incoming Messages**[cite: 1]
*   **Asynchronous Processing**: The `tokio::spawn` function is used to handle incoming messages in a new asynchronous task, which allows the main task to return immediately without waiting for all chat messages to be processed.[cite: 1]
*   **Message Handling Loop**: `while let Some(message) = stream.message().await.unwrap_or_else(|_| None)` continuously tries to receive new messages from the client, handling each message as it arrives. The use of `unwrap_or_else(|_| None)` ensures that any errors in message reception do not crash the service; instead, they stop the processing loop gracefully.[cite: 1]

**Message Response**[cite: 1]
*   **Crafting Replies**: For each received message, a reply is constructed using the received data. This implementation simply echoes back a predefined message appended to the original message, which serves as an acknowledgment or placeholder for more complex logic.[cite: 1]
*   **Sending the Response**: `tx.send(Ok(reply)).await.unwrap_or_else(|_| {});` sends the crafted message back through the channel. The use of await here ensures that the send operation does not block the current task, waiting instead for the channel to be ready to receive the message.[cite: 1]

**Streaming Response to Client**[cite: 1]
*   **Converting Receiver to Stream**: `Ok(Response::new(ReceiverStream::new(rx)))` converts the receiving end of the channel (rx) into a ReceiverStream that can be returned as part of a gRPC stream response. This stream is then wrapped in a Response object and returned to the client, allowing it to receive the responses asynchronously as they are sent.[cite: 1]

43. Still in grpc\_server.rs, Implement ChatServices in the main function.[cite: 1]
```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;
    let payment_service = MyPaymentService::default();
    let transaction_service = MyTransactionService::default();
    let chat_service = MyChatService::default();

    Server::builder()
        .add_service(PaymentServiceServer::new(payment_service))
        .add_service(TransactionServiceServer::new(transaction_service))
        .add_service(ChatServiceServer::new(chat_service))
        .serve(addr)
        .await?;

    Ok(())
}
```
[cite: 1]

44. Code on the server is complete, we move on to the grpc\_client.rs file[cite: 1]

45. Use necessary package from tokio and tonic[cite: 1]
```rust
use tonic::transport::Channel;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tokio::sync::mpsc::{Sender, Receiver};
use tokio::io::{self, AsyncBufReadExt};
```
[cite: 1]

46. Add necessary services[cite: 1]
```rust
use services::{
    payment_service_client::PaymentServiceClient, PaymentRequest,
    transaction_service_client::TransactionServiceClient, TransactionRequest,
    chat_service_client::ChatServiceClient, ChatMessage
};
```
[cite: 1]

47. Creating Channel and Client:[cite: 1]
```rust
let channel = Channel::from_static("http://[::1]:50051").connect().await?;
let mut client = ChatServiceClient::new(channel);
```
[cite: 1]
*   `let channel = Channel::from_static("[http://[::1]:50051](http://[::1]:50051)").connect().await?;`: This line establishes a gRPC channel connecting to the server running on localhost at port 50051. Students will need to replace this with the appropriate server address if it differs.[cite: 1]
*   `let mut client = ChatServiceClient::new(channel);`: Initializes a new gRPC client for the ChatService using the previously created channel.[cite: 1]

48. Setting Up Communication Channels:[cite: 1]
`let (tx, rx): (Sender<ChatMessage>, Receiver<ChatMessage>) = mpsc::channel(32);`[cite: 1]
Creates a bounded multi-producer, single-consumer (MPSC) channel to communicate between the main thread and the background task. This channel allows the main thread to send messages to the background task for processing.[cite: 1]

49. Background Task for Sending Messages[cite: 1]
```rust
tokio::spawn(async move {
    let stdin = io::stdin();
    let mut reader = io::BufReader::new(stdin).lines();

    while let Ok(Some(line)) = reader.next_line().await {
        if line.trim().is_empty() {
            continue;
        }

        let message = ChatMessage {
            user_id: "user_123".to_string(),
            message: line,
        };

        if tx.send(message).await.is_err() {
            eprintln!("Failed to send message to server.");
            break;
        }
    }
});
```
[cite: 1]
*   **Spawning Background Task**: `tokio::spawn(async move { ... });`: Spawns a background task using tokio::spawn. This task continuously reads input from the console and sends it to the server.[cite: 1]
*   **Reading User Input**: `let stdin = io::stdin(); let mut reader = io::BufReader::new(stdin).lines();`: Initializes a buffered reader to read input from the console.[cite: 1]
*   `while let Ok(Some(line)) = reader.next_line().await { ... }`: Loops to continuously read input from the console.[cite: 1]
*   **Sending Messages to Server**: `let message = ChatMessage { user_id: "user_123".to_string(), message: line, };`: Constructs a ChatMessage from the input line.[cite: 1]
*   `if tx.send(message).await.is_err() { ... }`: Sends the constructed message to the server via the channel. If an error occurs during sending, it prints an error message and breaks the loop.[cite: 1]

50. Chat with the server[cite: 1]
```rust
let request = tonic::Request::new(ReceiverStream::new(rx));
let mut response_stream = client.chat(request).await?.into_inner();

while let Some(response) = response_stream.message().await? {
    println!("Server says: {:?}", response);
}
```
[cite: 1]
*   **Creating Request with Message Stream**: `let request = tonic::Request::new(ReceiverStream::new(rx));` Constructs a gRPC request with a streaming message containing messages received from the background task.[cite: 1]
*   **Initiating Chat with Server**: `let mut response_stream = client.chat(request).await?.into_inner();`: Initiates a chat with the server by calling the chat method of the ChatService client. This method returns a stream of responses from the server.[cite: 1]
*   **Processing Server Responses**: `while let Some(response) = response_stream.message().await? { ... }`: Loops to continuously receive and print responses from the server.[cite: 1]

51. Run gRPC server for test the chat service with command: `cargo run --bin grpc-server`[cite: 1]

52. Run gRPC client for test the chat service with command `cargo run --bin grpc-client`[cite: 1]

53. Type a message in the grpc client console and you will immediately get a chat response from the server.[cite: 1]
```text
tidak bisa login
Server says: ChatMessage { user_id: "user_123", message: "Terima kasih telah melakukan chat kepada CS virtual. Pesan anda akan dibalas pada jam kerja. pesan anda tidak bisa login" }
lupa password
Server says: ChatMessage { user_id: "user_123", message: "Terima kasih telah melakukan chat kepada CS virtual. Pesan anda akan dibalas pada jam kerja, pesan anda lupa password" }
```
[cite: 1]

54. Commit your changes to Git with the message: "Chat Service Implementation"[cite: 1]

---

### Reflection[cite: 1]

1.  What are the key differences between unary, server streaming, and bi-directional streaming RPC (Remote Procedure Call) methods, and in what scenarios would each be most suitable?[cite: 1]
2.  What are the potential security considerations involved in implementing a gRPC service in Rust, particularly regarding authentication, authorization, and data encryption?[cite: 1]
3.  What are the potential challenges or issues that may arise when handling bidirectional streaming in Rust gRPC, especially in scenarios like chat applications?[cite: 1]
4.  What are the advantages and disadvantages of using the `tokio_stream::wrappers::ReceiverStream` for streaming responses in Rust gRPC services?[cite: 1]
5.  In what ways could the Rust gRPC code be structured to facilitate code reuse and modularity, promoting maintainability and extensibility over time?[cite: 1]
6.  In the MyPaymentService implementation, what additional steps might be necessary to handle more complex payment processing logic?[cite: 1]
7.  What impact does the adoption of gRPC as a communication protocol have on the overall architecture and design of distributed systems, particularly in terms of interoperability with other technologies and platforms?[cite: 1]
8.  What are the advantages and disadvantages of using HTTP/2, the underlying protocol for gRPC, compared to HTTP/1.1 or HTTP/1.1 with WebSocket for REST APIs?[cite: 1]
9.  How does the request-response model of REST APIs contrast with the bidirectional streaming capabilities of gRPC in terms of real-time communication and responsiveness?[cite: 1]
10. What are the implications of the schema-based approach of gRPC, using Protocol Buffers, compared to the more flexible, schema-less nature of JSON in REST API payloads?[cite: 1]

Please write your reflection on the README.md file.[cite: 1]

---

### Grading Scheme[cite: 1]

**Scale**[cite: 1]
All components will be scored on scale 0-4. Grade 4 is the highest grade, equivalent to A. Score 0 is for not submitting.[cite: 1]

**Components**[cite: 1]
*   80% - Commits (Tutorial)[cite: 1]
*   20% - Reflections[cite: 1]

**Rubrics**[cite: 1]

| | Score 4 | Score 3 | Score 2 | Score 1 |
| :--- | :--- | :--- | :--- | :--- |
| **Commits (Tutorial)** | 100% of the commits are correct according to the tutorial. | >=75% of the commits are correct. | >=50% of the commits are correct. | <50% of the commits are correct. |
| **Reflections** | The description is sound, and the analysis is comprehensive. | The description is sound. | The description is not sound although still related. | The description is not sound. It is not related to the topics. |

[cite: 1]</ChatMessage></ChatMessage></ChatMessage></TransactionRequest>