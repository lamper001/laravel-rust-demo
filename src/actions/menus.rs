use std::collections::HashSet;

use serde::Serialize;

use crate::models::{Menu, User};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuNode {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub title: String,
    pub code: String,
    pub path: String,
    pub icon: Option<String>,
    pub sort_order: i64,
    pub permission_code: Option<String>,
    pub children: Vec<MenuNode>,
}

pub async fn sidebar(user: &User, codes: &[String]) -> laravel::Result<Vec<MenuNode>> {
    let menus: Vec<Menu> = Menu::query()
        .filter(Menu::is_visible.eq(true) & Menu::not_deleted())
        .order_by(Menu::sort_order)
        .order_by(Menu::id)
        .get()
        .await?;

    let allowed = |menu: &Menu| {
        user.is_super_admin
            || menu
                .permission_code
                .as_deref()
                .is_none_or(|code| codes.iter().any(|allowed| allowed.as_str() == code))
    };

    let group_ids: HashSet<i64> = menus
        .iter()
        .filter(|menu| menus.iter().any(|candidate| candidate.parent_id == Some(menu.id)))
        .map(|menu| menu.id)
        .collect();

    let mut visible_ids = HashSet::new();

    for menu in &menus {
        if !allowed(menu) {
            continue;
        }

        let mut current = Some(menu.id);
        let mut ancestors = HashSet::new();

        while let Some(id) = current {
            if !ancestors.insert(id) {
                break;
            }

            visible_ids.insert(id);
            current = menus
                .iter()
                .find(|candidate| candidate.id == id)
                .and_then(|candidate| candidate.parent_id);
        }
    }

    let visible = menus
        .into_iter()
        .filter(|menu| visible_ids.contains(&menu.id))
        .collect();

    Ok(build_tree(visible, None, &group_ids))
}

fn build_tree(menus: Vec<Menu>, parent: Option<i64>, group_ids: &HashSet<i64>) -> Vec<MenuNode> {
    let (children, remaining): (Vec<Menu>, Vec<Menu>) = menus.into_iter().partition(|menu| menu.parent_id == parent);

    children
        .into_iter()
        .filter_map(|menu| {
            let id = menu.id;
            let children = build_tree(remaining.clone(), Some(id), group_ids);

            if group_ids.contains(&id) && children.is_empty() {
                return None;
            }

            Some(MenuNode {
                id,
                parent_id: menu.parent_id,
                title: menu.title,
                code: menu.code,
                path: menu.path,
                icon: menu.icon,
                sort_order: menu.sort_order,
                permission_code: menu.permission_code,
                children,
            })
        })
        .collect()
}
