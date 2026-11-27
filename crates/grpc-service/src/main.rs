use service_proto::v1::{
    core_service_server::{CoreService, CoreServiceServer},
    ClampRequest, ClampResponse, SaturatingAddRequest, SaturatingAddResponse,
};
use tonic::{transport::Server, Request, Response, Status};

#[derive(Debug, Default)]
pub struct CoreServiceImpl;

#[tonic::async_trait]
impl CoreService for CoreServiceImpl {
    async fn clamp(
        &self,
        request: Request<ClampRequest>,
    ) -> Result<Response<ClampResponse>, Status> {
        let req = request.into_inner();

        // Enforce the verified core's precondition (`min <= max`) at the gRPC boundary.
        if req.min > req.max {
            return Err(Status::invalid_argument(
                "invalid range: min must be <= max",
            ));
        }

        let result = rust_hax_lean_template::clamp_u32(req.value, req.min, req.max);
        Ok(Response::new(ClampResponse { result }))
    }

    async fn saturating_add(
        &self,
        request: Request<SaturatingAddRequest>,
    ) -> Result<Response<SaturatingAddResponse>, Status> {
        let req = request.into_inner();
        let result = rust_hax_lean_template::saturating_add_u32(req.a, req.b);
        Ok(Response::new(SaturatingAddResponse { result }))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "grpc_service=info".into()),
        )
        .init();

    let addr = "0.0.0.0:50051".parse()?;
    tracing::info!("grpc-service listening on {addr}");

    Server::builder()
        .add_service(CoreServiceServer::new(CoreServiceImpl))
        .serve(addr)
        .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tonic::Code;

    #[tokio::test]
    async fn grpc_clamp_works() {
        let svc = CoreServiceImpl;
        let res = svc
            .clamp(Request::new(ClampRequest {
                value: 42,
                min: 1,
                max: 10,
            }))
            .await
            .unwrap()
            .into_inner();
        assert_eq!(res.result, 10);
    }

    #[tokio::test]
    async fn grpc_clamp_rejects_invalid_range() {
        let svc = CoreServiceImpl;
        let err = svc
            .clamp(Request::new(ClampRequest {
                value: 5,
                min: 20,
                max: 10,
            }))
            .await
            .unwrap_err();
        assert_eq!(err.code(), Code::InvalidArgument);
    }

    #[tokio::test]
    async fn grpc_saturating_add_works() {
        let svc = CoreServiceImpl;
        let res = svc
            .saturating_add(Request::new(SaturatingAddRequest {
                a: u32::MAX,
                b: 10,
            }))
            .await
            .unwrap()
            .into_inner();
        assert_eq!(res.result, u32::MAX);
    }
}
