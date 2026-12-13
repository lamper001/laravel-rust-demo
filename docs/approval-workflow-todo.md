# 权限申请审批 —— 实施 TODO

> 对应设计文档：`docs/approval-workflow.md`。
> 按阶段执行，每阶段结束可独立验证。实现前先加载对应 skill 查证框架 API（见底部「待验证」）。

## Phase 1 · 引擎底座 ✅

- [x] 迁移：`workflow_definitions` / `workflow_nodes` / `workflow_instances` / `workflow_tasks` / `workflow_records`
- [x] 模型：`WorkflowDefinition` / `WorkflowNode` / `WorkflowInstance` / `WorkflowTask` / `WorkflowRecord` + 状态枚举（`#[model]`，对齐现有软删除约定）
- [x] `src/actions/approval.rs`：`submit` / `approve` / `reject` / `withdraw`，节点推进，幂等条件更新（引擎 + 审批人解析合并在一个文件，贴合 `src/actions/` 约定）
- [x] 审批人解析（`SuperAdmin` / `Permission` / `Role` / `User`）
- [x] 引擎单测（推进 / 或签取消兄弟任务 / 幂等 / 驳回 / 撤回 / 角色规则 / 发起人排除），8 个全绿

## Phase 2 · 权限申请业务 ✅

- [x] 迁移：`role_applications` + `roles.approval_workflow_id` + `role_user.expires_at`
- [x] 模型：`RoleApplication` + `Duration` 枚举（`1个月/3个月/半年/1年`）+ `Membership` join_row（`expires_at`）
- [x] `rbac.rs` 扩展：`grant_roles(user, role_ids, expires_at)`（带到期时间 attach）+ `revoke_expired_roles`
- [x] handler `approvals.rs`：`index` / `create` / `store`（按流程拆分多单 → 建单建实例）/ `show` / `withdraw`
- [x] handler `approval_tasks.rs`：`index`（待办/已办）/ `approve` / `reject`
- [x] 授权落库：实例 `Approved` 后 `grant_roles` + 更新申请状态（同一事务内）
- [x] 到期回收定时任务（每小时 `revoke_expired_roles`，直接写 `AuditLog`，因无 HTTP 请求上下文）
- [x] 申请校验：不能申请已拥有 / 系统角色；有效期四档预设；按 `approval_workflow_id` 拆单
- [x] Feature 测试 6 个全绿

## Phase 3 · 流程配置（管理端） ✅

- [x] handler `admin/workflows.rs`（定义 CRUD + 角色流程映射）+ `admin/workflow_nodes.rs`（节点 CRUD，`sort_order` 自动递增）
- [x] `Admin/Workflows/Index.tsx` + `Create.tsx` + `Edit.tsx`（节点弹窗编辑 + 角色勾选映射）
- [x] 菜单「流程配置」（`/admin/workflows`，`approvals.manage`）

## Phase 4 · 前端 ✅

- [x] `Approvals/Index.tsx`（我的申请列表 + 发起入口）
- [x] `Approvals/Create.tsx`（角色多选 + 有效期四档 + 理由）
- [x] `Approvals/Show.tsx`（时间线 + 同意/驳回/撤回）
- [x] `ApprovalTasks/Index.tsx`（待办/已办 Tabs）
- [x] 类型 `types/approval.ts` + 展示工具 `lib/approval.ts`
- [x] 后端补数据：`show` 加 `my_task`、`approval_tasks::index` 返回标题+应用 id

## Phase 5 · 收尾 ✅

- [x] Feature 测试（申请拆分 / 审批授权带有效期 / 驳回不授权 / 到期回收 / 越权审批 / 校验），共 14 个
- [x] `cargo clippy --all-targets` / `npm run check` / `npm run types:check` 全部通过
- [x] `cargo test` 全绿
- [ ] `cargo fmt`（仓库有既有 fmt 漂移，未全局执行）
- [ ] `docs/approval-workflow.md` 偏差说明（引擎落于 `src/actions/approval.rs`、回收审计直接写 AuditLog、show/index 补数据）

## 待验证的框架 API ✅（已全部查证）

- [x] scheduler 定时任务 API：用 `schedule.call(pub_async_fn).hourly()`（`scheduling.md`）
- [x] `BelongsToMany` 带 pivot 额外列：用 `#[join_row]` + `BelongsToMany<_, Membership>` + `joined!`（`model-relationships.md`）
- [x] JSON 数组列：用 `serde_json::Value`（`models.md`）
