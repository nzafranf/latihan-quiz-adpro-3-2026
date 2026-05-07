use tonic::{transport::Server, Request, Response, Status};
use std::sync::{Arc, Mutex};
use counter::counter_service_server::{CounterService, CounterServiceServer};
use counter::{IncrementRequest, CounterResponse, Empty};

pub mod counter {
    tonic::include_proto!("counter");
}

pub struct MyCounter {  
    // TODO: Define the shared state field here using Arc and Mutex
}

#[tonic::async_trait]
impl CounterService for MyCounter {
    async fn increment(
        &self,
        request: Request<IncrementRequest>,
    ) -> Result<Response<CounterResponse>, Status> {
        let amt = request.into_inner().amount;
        
        // TODO: 1. Lock the mutex
        // TODO: 2. Increment the value
        // TODO: 3. Return the new total in a CounterResponse
        
        unimplemented!()
    }

    async fn get_total(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<CounterResponse>, Status> {
        // TODO: 1. Lock the mutex
        // TODO: 2. Return the current value in a CounterResponse
        
        unimplemented!()
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;

    // TODO: Initialize the shared counter state (starting at 0)
    
    // TODO: Instantiate the service with the shared state
    // let service = MyCounter { ... };

    println!("CounterServer listening on {}", addr);

    /* 
    Server::builder()
        .add_service(CounterServiceServer::new(service))
        .serve(addr)
        .await?;
    */

    Ok(())
}
