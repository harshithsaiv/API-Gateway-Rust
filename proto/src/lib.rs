// Generated protobuf modules
pub mod generated {
    pub mod echo {
        // tonic::include_proto!("echo.v1");
    }
}

// Re-export for convenience
pub use generated::echo::*;

// Common types and utilities for proto handling
pub mod types {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct RequestContext {
        pub tenant_id: String,
        pub request_id: String,
        pub correlation_id: Option<String>,
        pub timestamp: i64,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ApiError {
        pub code: String,
        pub message: String,
        pub details: Option<String>,
    }
}