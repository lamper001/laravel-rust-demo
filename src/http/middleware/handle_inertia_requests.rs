use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::menus;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let (permissions, menu_tree) = match &user {
            Some(user) => {
                let permissions = user.permission_codes().await?;
                let menu_tree = menus::sidebar(user, &permissions).await?;

                (permissions, menu_tree)
            }
            None => (Vec::new(), Vec::new()),
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => inertia::always(json!({
                "user": user.as_ref().map(|user| json!({
                    "id": user.id,
                    "name": user.name,
                    "email": user.email,
                    "isActive": user.is_active,
                    "isSuperAdmin": user.is_super_admin,
                })),
                "permissions": permissions,
                "menus": menu_tree,
            })),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
