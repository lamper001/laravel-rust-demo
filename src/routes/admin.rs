use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::admin::{
    audit_logs, bulk_users, cache, enum_values, enums, failed_jobs, jobs, login_logs, menus, permissions,
    role_permissions, roles, scheduled_tasks, user_passwords, user_roles, user_sessions, user_statuses, users,
    workflow_nodes, workflows,
};
use crate::http::handlers::dashboard;
use crate::http::handlers::profile;
use crate::http::middleware::{ensure_active, require_permission};

pub fn routes(route: &mut Router) {
    route
        .get("/dashboard", dashboard::show)
        .middleware(Authenticate)
        .middleware(ensure_active);

    route.middleware(Authenticate).middleware(ensure_active).group(|route| {
        route.get("/profile", profile::show);
        route.get("/profile/avatar", profile::avatar);
        route.post("/profile/avatar", profile::update_avatar);
        route.put("/profile", profile::update);
        route.patch("/profile", profile::update);
        route.put("/profile/password", profile::update_password);
        route.patch("/profile/password", profile::update_password);
    });

    route
        .prefix("/admin")
        .middleware(Authenticate)
        .middleware(ensure_active)
        .group(|route| {
            route
                .get("/users", users::index)
                .middleware(require_permission("users.view"));
            route
                .get("/users/create", users::create)
                .middleware(require_permission("users.create"));
            route
                .post("/users", users::store)
                .middleware(require_permission("users.create"));
            route
                .post("/users/bulk", bulk_users::store)
                .middleware(require_permission("users.bulk"));
            route
                .put("/users/{user}/roles", user_roles::update)
                .middleware(require_permission("users.assign_roles"));
            route
                .patch("/users/{user}/roles", user_roles::update)
                .middleware(require_permission("users.assign_roles"));
            route
                .put("/users/{user}/status", user_statuses::update)
                .middleware(require_permission("users.toggle_status"));
            route
                .patch("/users/{user}/status", user_statuses::update)
                .middleware(require_permission("users.toggle_status"));
            route
                .put("/users/{user}/password", user_passwords::update)
                .middleware(require_permission("users.reset_password"));
            route
                .patch("/users/{user}/password", user_passwords::update)
                .middleware(require_permission("users.reset_password"));
            route
                .delete("/users/{user}/sessions", user_sessions::destroy)
                .middleware(require_permission("users.kick"));
            route
                .get("/users/{user}/edit", users::edit)
                .middleware(require_permission("users.update"));
            route
                .put("/users/{user}", users::update)
                .middleware(require_permission("users.update"));
            route
                .patch("/users/{user}", users::update)
                .middleware(require_permission("users.update"));
            route
                .delete("/users/{user}", users::destroy)
                .middleware(require_permission("users.delete"));
            route
                .get("/users/{user}", users::show)
                .middleware(require_permission("users.view"));

            route
                .get("/roles", roles::index)
                .middleware(require_permission("roles.view"));
            route
                .get("/roles/create", roles::create)
                .middleware(require_permission("roles.create"));
            route
                .post("/roles", roles::store)
                .middleware(require_permission("roles.create"));
            route
                .put("/roles/{role}/permissions", role_permissions::update)
                .middleware(require_permission("roles.assign_permissions"));
            route
                .patch("/roles/{role}/permissions", role_permissions::update)
                .middleware(require_permission("roles.assign_permissions"));
            route
                .get("/roles/{role}/edit", roles::edit)
                .middleware(require_permission("roles.update"));
            route
                .put("/roles/{role}", roles::update)
                .middleware(require_permission("roles.update"));
            route
                .patch("/roles/{role}", roles::update)
                .middleware(require_permission("roles.update"));
            route
                .delete("/roles/{role}", roles::destroy)
                .middleware(require_permission("roles.delete"));

            route
                .get("/workflows", workflows::index)
                .middleware(require_permission("approvals.manage"));
            route
                .get("/workflows/create", workflows::create)
                .middleware(require_permission("approvals.manage"));
            route
                .post("/workflows", workflows::store)
                .middleware(require_permission("approvals.manage"));
            route
                .get("/workflows/{workflow_definition}/edit", workflows::edit)
                .middleware(require_permission("approvals.manage"));
            route
                .put("/workflows/{workflow_definition}", workflows::update)
                .middleware(require_permission("approvals.manage"));
            route
                .patch("/workflows/{workflow_definition}", workflows::update)
                .middleware(require_permission("approvals.manage"));
            route
                .delete("/workflows/{workflow_definition}", workflows::destroy)
                .middleware(require_permission("approvals.manage"));
            route
                .post("/workflows/{workflow_definition}/nodes", workflow_nodes::store)
                .middleware(require_permission("approvals.manage"));
            route
                .put("/workflow-nodes/{workflow_node}", workflow_nodes::update)
                .middleware(require_permission("approvals.manage"));
            route
                .patch("/workflow-nodes/{workflow_node}", workflow_nodes::update)
                .middleware(require_permission("approvals.manage"));
            route
                .delete("/workflow-nodes/{workflow_node}", workflow_nodes::destroy)
                .middleware(require_permission("approvals.manage"));

            route
                .get("/permissions", permissions::index)
                .middleware(require_permission("permissions.view"));
            route
                .get("/permissions/create", permissions::create)
                .middleware(require_permission("permissions.create"));
            route
                .post("/permissions", permissions::store)
                .middleware(require_permission("permissions.create"));
            route
                .get("/permissions/{permission}/edit", permissions::edit)
                .middleware(require_permission("permissions.update"));
            route
                .put("/permissions/{permission}", permissions::update)
                .middleware(require_permission("permissions.update"));
            route
                .patch("/permissions/{permission}", permissions::update)
                .middleware(require_permission("permissions.update"));
            route
                .delete("/permissions/{permission}", permissions::destroy)
                .middleware(require_permission("permissions.delete"));

            route
                .get("/menus", menus::index)
                .middleware(require_permission("menus.view"));
            route
                .get("/menus/create", menus::create)
                .middleware(require_permission("menus.create"));
            route
                .post("/menus", menus::store)
                .middleware(require_permission("menus.create"));
            route
                .get("/menus/{menu}/edit", menus::edit)
                .middleware(require_permission("menus.update"));
            route
                .put("/menus/{menu}", menus::update)
                .middleware(require_permission("menus.update"));
            route
                .patch("/menus/{menu}", menus::update)
                .middleware(require_permission("menus.update"));
            route
                .delete("/menus/{menu}", menus::destroy)
                .middleware(require_permission("menus.delete"));

            route
                .get("/enums", enums::index)
                .middleware(require_permission("enums.view"));
            route
                .get("/enums/create", enums::create)
                .middleware(require_permission("enums.create"));
            route
                .post("/enums", enums::store)
                .middleware(require_permission("enums.create"));
            route
                .get("/enums/{enum_group}/edit", enums::edit)
                .middleware(require_permission("enums.update"));
            route
                .put("/enums/{enum_group}", enums::update)
                .middleware(require_permission("enums.update"));
            route
                .patch("/enums/{enum_group}", enums::update)
                .middleware(require_permission("enums.update"));
            route
                .delete("/enums/{enum_group}", enums::destroy)
                .middleware(require_permission("enums.delete"));
            route
                .post("/enums/{enum_group}/values", enum_values::store)
                .middleware(require_permission("enums.update"));
            route
                .put("/enums/values/{enum_value}", enum_values::update)
                .middleware(require_permission("enums.update"));
            route
                .patch("/enums/values/{enum_value}", enum_values::update)
                .middleware(require_permission("enums.update"));
            route
                .delete("/enums/values/{enum_value}", enum_values::destroy)
                .middleware(require_permission("enums.update"));

            route
                .get("/jobs", jobs::index)
                .middleware(require_permission("jobs.view"));
            route
                .get("/jobs/failed", failed_jobs::index)
                .middleware(require_permission("jobs.view"));
            route
                .get("/jobs/failed/{failed_job}", failed_jobs::show)
                .middleware(require_permission("jobs.view"));
            route
                .delete("/jobs/failed/{failed_job}", failed_jobs::destroy)
                .middleware(require_permission("jobs.delete"));
            route
                .get("/jobs/{job}", jobs::show)
                .middleware(require_permission("jobs.view"));
            route
                .delete("/jobs/{job}", jobs::destroy)
                .middleware(require_permission("jobs.delete"));

            route
                .get("/scheduled-tasks", scheduled_tasks::index)
                .middleware(require_permission("schedule.view"));
            route
                .post("/scheduled-tasks/{task}/run", scheduled_tasks::run)
                .middleware(require_permission("schedule.run"));

            route
                .get("/cache", cache::index)
                .middleware(require_permission("cache.view"));
            route
                .post("/cache/{store}/clear", cache::clear)
                .middleware(require_permission("cache.clear"));
            route
                .post("/cache/keys/delete", cache::destroy)
                .middleware(require_permission("cache.clear"));

            route
                .get("/audit-logs", audit_logs::index)
                .middleware(require_permission("audit_logs.view"));
            route
                .get("/audit-logs/{audit_log}", audit_logs::show)
                .middleware(require_permission("audit_logs.view"));

            route
                .get("/login-logs", login_logs::index)
                .middleware(require_permission("login_logs.view"));
            route
                .get("/login-logs/{login_log}", login_logs::show)
                .middleware(require_permission("login_logs.view"));
        });
}
