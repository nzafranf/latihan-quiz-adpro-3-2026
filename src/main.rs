use tonic::{transport::Server, Request, Response, Status};
use std::sync::{Arc, Mutex};
use counter::counter_service_server::{CounterService, CounterServiceServer};
use counter::{IncrementRequest, CounterResponse, Empty};

pub mod counter {
    tonic::include_proto!("counter");
}

pub struct MyCounter {
    value: Arc<Mutex<i32>>,
}

#[tonic::async_trait]
impl CounterService for MyCounter {
    async fn increment(
        &self,
        request: Request<IncrementRequest>,
    ) -> Result<Response<CounterResponse>, Status> {
        let amt = request.into_inner().amount;

        let mut val = self.value.lock().map_err(|_| Status::internal("Lock poisoned"))?;
        *val += amt;
        let total = *val;

        Ok(Response::new(CounterResponse { total }))
    }

    async fn get_total(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<CounterResponse>, Status> {
        let val = self.value.lock().map_err(|_| Status::internal("Lock poisoned"))?;
        let total = *val;

        Ok(Response::new(CounterResponse { total }))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;

    let counter_state = Arc::new(Mutex::new(0));

    let service = MyCounter { value: counter_state };

    println!("CounterServer listening on {}", addr);

    Server::builder()
        .add_service(CounterServiceServer::new(service))
        .serve(addr)
        .await?;

    Ok(())
}

