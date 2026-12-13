mod support;

use app::models::{EnumGroup, EnumValue};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_can_manage_enum_groups_and_values(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;

    app.post("/admin/enums")
        .acting_as(&admin)
        .form([("code", "Order_Status"), ("name", "订单状态")])
        .await
        .assert_redirect_to("/admin/enums");

    app.assert_database_has("enum_groups", json!({ "code": "order_status", "name": "订单状态" }))
        .await;

    let group = EnumGroup::first_where(EnumGroup::code.eq("order_status"))
        .await?
        .expect("created group");

    app.post(format!("/admin/enums/{}/values", group.id))
        .acting_as(&admin)
        .form([
            ("code", "Pending"),
            ("label", "待支付"),
            ("sort_order", "1"),
            ("is_enabled", "1"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "enum_values",
        json!({ "group_id": group.id, "code": "pending", "label": "待支付", "is_enabled": true }),
    )
    .await;

    let value = EnumValue::first_where(EnumValue::group_id.eq(group.id) & EnumValue::code.eq("pending"))
        .await?
        .expect("created value");

    app.put(format!("/admin/enums/values/{}", value.id))
        .acting_as(&admin)
        .form([
            ("code", "pending"),
            ("label", "待付款"),
            ("sort_order", "1"),
            ("is_enabled", "1"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has("enum_values", json!({ "id": value.id, "label": "待付款" }))
        .await;

    app.delete(format!("/admin/enums/values/{}", value.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_database_has("enum_values", json!({ "id": value.id })).await;
    app.assert_database_missing("enum_values", json!({ "id": value.id, "deleted_at": null }))
        .await;

    app.put(format!("/admin/enums/{}", group.id))
        .acting_as(&admin)
        .form([("code", "order_status"), ("name", "订单状态(新)")])
        .await
        .assert_redirect();

    app.assert_database_has("enum_groups", json!({ "id": group.id, "name": "订单状态(新)" }))
        .await;

    app.delete(format!("/admin/enums/{}", group.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/enums");

    app.assert_database_has("enum_groups", json!({ "id": group.id })).await;
    app.assert_database_missing("enum_groups", json!({ "id": group.id, "deleted_at": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_dict_helper_resolves_labels(_app: Application) -> laravel::Result<()> {
    let group = create!(EnumGroup {
        code: "test_status",
        name: "测试状态",
        is_system: false,
    })
    .await?;

    create!(EnumValue {
        group_id: group.id,
        code: "on",
        label: "开启",
        sort_order: 0,
        is_enabled: true,
    })
    .await?;

    assert_eq!(
        app::actions::dict::label("test_status", "on").await?,
        Some("开启".to_owned())
    );
    assert!(app::actions::dict::exists("test_status", "on").await?);
    assert_eq!(app::actions::dict::label("test_status", "off").await?, None);

    Ok(())
}
