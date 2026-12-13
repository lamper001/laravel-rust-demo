use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{approval_tasks, approvals, registrations, sessions, welcome};
use crate::http::middleware::ensure_active;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(5).bucket("registrations"));
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).middleware(ensure_active).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/approvals", approvals::index);
        route.get("/approvals/create", approvals::create);
        route.post("/approvals", approvals::store);
        route.get("/approvals/{role_application}", approvals::show);
        route.post("/approvals/{role_application}/withdraw", approvals::withdraw);

        route.get("/approval-tasks", approval_tasks::index);
        route.get("/approval-tasks/finished", approval_tasks::index);
        route.post("/approval-tasks/{workflow_task}/approve", approval_tasks::approve);
        route.post("/approval-tasks/{workflow_task}/reject", approval_tasks::reject);
        route.post("/approval-tasks/{workflow_task}/transfer", approval_tasks::transfer);
        route.post(
            "/approval-tasks/{workflow_task}/add-signers",
            approval_tasks::add_signers,
        );
    });

    crate::routes::admin::routes(route);

    route.fallback(async || laravel::abort(404));
}
