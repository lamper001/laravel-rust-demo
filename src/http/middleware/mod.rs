#[path = "ensure_active.rs"]
mod ensure_active_middleware;
mod handle_inertia_requests;
#[path = "require_permission.rs"]
mod require_permission_middleware;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use ensure_active_middleware::ensure_active;
pub use handle_inertia_requests::HandleInertiaRequests;
pub use require_permission_middleware::require_permission;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
