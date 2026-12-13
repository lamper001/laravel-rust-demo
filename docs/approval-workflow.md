# 通用业务审批工作流 —— 设计方案

> 首个接入业务：**权限申请审批**（用户申请角色 → 多级审批 → 通过后按有效期临时授权 → 到期自动回收）。
> 引擎本身与业务解耦，后续新增业务类型 = 新增一张业务表 + 一个流程定义，不动引擎。

## 1. 已确认决策

| # | 决策点 | 结论 |
|---|--------|------|
| 1 | 申请对象 | **角色**（排除 `is_system` 角色，`super_admin` 不可被申请） |
| 2 | 审批层级 | **多级、数据驱动、按角色配置**（`role → workflow_definition` 映射） |
| 3 | 审批人 | **超管 + 持有 `approvals.approve` 权限者**（超管天然拥有全部权限码，被 Permission 规则覆盖） |
| 4 | 有效期 | **必填**，预设四档：1 个月 / 3 个月 / 半年 / 1 年 |
| 5 | 多角色申请 | 按流程**自动拆成多个申请单**（每个流程分组一张申请单 + 一个流程实例） |
| 6 | 审批动作 | **同意 / 驳回 / 撤回**（转交/加签/退回后续加） |
| 7 | 流程配置 | **Seeder 内置默认流程 + 简单管理页**（节点编辑、角色映射），不上可视化编排器 |
| 8 | 签署方式 | 本期只实现**或签**（任一审批人通过即节点通过），会签/依次签留枚举位 |

## 2. 总体架构

三个原则：

1. **定义 / 实例分离**：流程「长什么样」存在定义表（模板），「某一次走到哪了」存在实例表（运行时）。引擎只认实例。
2. **数据驱动**：节点、顺序、审批人规则都在库表里，多级流程可配置，无需改代码。
3. **业务解耦**：实例通过 `subject_type + subject_id` 多态关联业务表，引擎不知道「权限申请」是什么，只负责推进状态。

## 3. 数据模型

### 3.1 通用引擎（5 表）

**`workflow_definitions` 流程定义**

| 字段 | 类型 | 说明 |
|---|---|---|
| id | i64 | |
| name | String | 流程名，如「权限申请-默认」 |
| code | String (unique) | 流程标识，如 `role_application_default` |
| description | Option\<String\> | |
| is_active | bool | 停用后不可再发起 |
| created_at / updated_at / deleted_at | Timestamp | 软删除 |

**`workflow_nodes` 流程节点（线性有序，本期无分支）**

| 字段 | 类型 | 说明 |
|---|---|---|
| id | i64 | |
| workflow_definition_id | i64 | 所属定义 |
| name | String | 节点名，如「一级审批」 |
| sort_order | i64 | 节点顺序 |
| approver_type | enum | `SuperAdmin` / `Permission` / `Role` / `User` |
| approver_value | Option\<String\> | 对应权限码 / 角色 code / 用户 id；`SuperAdmin` 为 NULL |
| sign_type | enum | `Any` / `All` / `Sequential`，本期只用 `Any` |
| created_at / updated_at | Timestamp | |

**`workflow_instances` 流程实例**

| 字段 | 类型 | 说明 |
|---|---|---|
| id | i64 | |
| workflow_definition_id | i64 | 采用的流程定义 |
| subject_type | String | 业务类型，如 `role_application` |
| subject_id | i64 | 业务主键 |
| title | String | 展示标题 |
| status | enum | `Pending` / `Approved` / `Rejected` / `Withdrawn` |
| current_node_id | Option\<i64\> | 当前节点；终态为 NULL |
| initiator_id | i64 | 发起人 |
| created_at / updated_at / deleted_at | Timestamp | |

**`workflow_tasks` 审批任务（待办）**

| 字段 | 类型 | 说明 |
|---|---|---|
| id | i64 | |
| workflow_instance_id | i64 | |
| workflow_node_id | i64 | 属于哪个节点 |
| assignee_id | i64 | 审批人 |
| status | enum | `Pending` / `Approved` / `Rejected` / `Cancelled` |
| action | Option\<String\> | `approve` / `reject` |
| comment | Option\<String\> | 审批意见 |
| acted_at | Option\<Timestamp\> | 处理时间 |
| created_at / updated_at | Timestamp | |

**`workflow_records` 审批记录（历史，只增不改）**

| 字段 | 类型 | 说明 |
|---|---|---|
| id | i64 | |
| workflow_instance_id | i64 | |
| workflow_node_id | Option\<i64\> | |
| operator_id | i64 | 操作人 |
| action | String | `submit` / `approve` / `reject` / `withdraw` / `grant` |
| comment | Option\<String\> | |
| created_at | Timestamp | |

### 3.2 权限申请业务表

**`role_applications` 权限申请（一个「流程分组」一张）**

| 字段 | 类型 | 说明 |
|---|---|---|
| id | i64 | |
| applicant_id | i64 | 申请人 |
| role_ids | JSON 数组 | 本次申请的角色 id（同一流程分组内） |
| duration | enum | `Month1` / `Month3` / `HalfYear` / `Year`（30/90/180/365 天） |
| expires_at | Timestamp | 提交时按 duration 计算 |
| reason | String | 申请理由 |
| status | enum | 冗余存实例状态，便于「我的申请」列表；引擎保证与实例同步 |
| workflow_instance_id | i64 | 关联流程实例 |
| created_at / updated_at / deleted_at | Timestamp | |

**对现有表的扩展**

- `roles` 新增 `approval_workflow_id: Option<i64>` —— 该角色被申请时走哪个流程；NULL 走默认流程。
- `role_user` 新增 `expires_at: Option<Timestamp>` —— 临时授权到期时间；NULL = 永久（现有授权不受影响）。

### 3.3 枚举

```rust
enum InstanceStatus { Pending, Approved, Rejected, Withdrawn }
enum TaskStatus    { Pending, Approved, Rejected, Cancelled }
enum NodeApproverType { SuperAdmin, Permission, Role, User }
enum SignType      { Any, All, Sequential } // 本期只实现 Any
enum Duration      { Month1, Month3, HalfYear, Year }
```

## 4. 状态机

**实例**：`Pending → Approved / Rejected / Withdrawn`
**任务**：`Pending → Approved / Rejected / Cancelled`（撤回时取消未完成任务）

转移规则：

- **提交**：创建实例（`Pending`）+ 激活首节点 + 为解析出的审批人各生成一条 `Pending` 任务。
- **同意**：条件更新 `status = Pending → Approved`（幂等，影响行数 0 说明已被处理，直接返回）。节点所有任务都 `Approved`（本期或签，任一即可）→ 推进：有下一节点则激活并生成任务，否则实例 `Approved` → 执行「授权」。
- **驳回**：任务 `Rejected`，实例 `Rejected`，不授权。
- **撤回**：仅发起人且实例 `Pending` 时可撤回 → 实例 `Withdrawn`，未完成任务置 `Cancelled`。

## 5. 审批人解析

按 `node.approver_type` 解析出审批人集合（排除发起人自己）：

| approver_type | 解析结果 |
|---|---|
| `SuperAdmin` | 所有 `is_super_admin && is_active` 用户 |
| `Permission` (value=权限码) | 持有该码的用户（**含超管**，因超管拥有全部权限） |
| `Role` (value=角色 code) | 该角色成员 |
| `User` (value=用户 id) | 指定用户（本期可不做） |

「超管 + `approvals.approve` 权限」这条决策即由 `Permission("approvals.approve")` 规则自然覆盖。

## 6. 授权与到期回收

**通过（实例 → `Approved`）时**，在一个 DB 事务内：

1. 对申请单每个角色调用 `rbac::grant_roles(user, &role_ids, Some(expires_at))` —— attach 到 `role_user` 并写入 `expires_at`。
2. 写 `workflow_record(action=grant)` + `audit::record`。
3. 更新 `role_application.status = Approved`。

**到期回收**：定时任务（每小时）删除 `role_user` 中 `expires_at < now()` 的行，逐条写审计。

**申请校验**：不能申请自己已拥有（永久或未过期）的角色；`is_system` 角色（含 `super_admin`）不出现在可选列表。

## 7. Handler 规划

```
src/http/handlers/approvals.rs        # index(我的申请) / create / store(提交→拆分→建单建实例) / show / withdraw
src/http/handlers/approval_tasks.rs   # index(待办/已办) / approve / reject
src/http/handlers/admin/workflows.rs  # 流程定义+节点 CRUD、角色流程映射
src/approval/engine.rs                # 状态机：submit/approve/reject/withdraw、节点推进、幂等条件更新
src/approval/resolvers.rs             # 审批人解析
src/actions/rbac.rs                   # 扩展：grant_roles(带 expires_at)、到期回收
```

路由：

```
# 自助区（登录即可，approvals.view / approvals.apply）
GET  /approvals              → 我的申请
GET  /approvals/create       → 申请表单
POST /approvals              → 提交
GET  /approvals/{app}        → 详情（含时间线）
POST /approvals/{app}/withdraw → 撤回

# 审批区（approvals.approve）
GET  /approval-tasks         → 待办/已办
POST /approval-tasks/{task}/approve → 同意
POST /approval-tasks/{task}/reject  → 驳回

# 管理区（approvals.manage）
/admin/workflows ...         → 流程定义/节点/映射
```

## 8. 权限码与菜单

新增权限码（`database/seeders/rbac.rs`）：

- `approvals`（父节点，权限申请）
- `approvals.view` —— 查看（我的申请/详情）
- `approvals.apply` —— 发起申请
- `approvals.approve` —— 审批（同时作为 `Permission` 审批规则的 value）
- `approvals.manage` —— 管理流程配置

新增菜单（顶层，普通用户可见，不放进「系统管理」组）：

- 「权限申请」`/approvals`（`approvals.view`）
- 「审批中心」`/approval-tasks`（`approvals.view`，列表内按是否持 `approvals.approve` 细分）
- 「流程配置」`/admin/workflows`（`approvals.manage`，放入「系统管理」组）

`super_admin` 在 seeder 里已自动获得全部权限码，无需额外处理。

## 9. 前端页面

```
resources/js/pages/Approvals/Index.tsx      我的申请列表 + 发起入口
resources/js/pages/Approvals/Create.tsx     申请表单（角色多选、有效期四档单选、理由）
resources/js/pages/Approvals/Show.tsx       详情：业务信息 + antd Steps 时间线 + 操作（同意/驳回/撤回）
resources/js/pages/ApprovalTasks/Index.tsx  待办/已办（Tabs）
resources/js/pages/Admin/Workflows/Index.tsx 流程定义列表
resources/js/pages/Admin/Workflows/Edit.tsx  节点编辑 + 角色映射
```

## 10. 迁移与 Seeder

**迁移**（按顺序）：

1. `create_workflow_definitions_table`
2. `create_workflow_nodes_table`
3. `create_workflow_instances_table`
4. `create_workflow_tasks_table`
5. `create_workflow_records_table`
6. `create_role_applications_table`
7. `add_approval_workflow_id_to_roles_table`
8. `add_expires_at_to_role_user_table`

**Seeder**：

- `rbac.rs`：新增上面权限码 + 菜单。
- 新增 `approval_workflows` seeder：内置默认流程「权限申请-默认」（单节点，`Permission("approvals.approve")`）。

## 11. 测试

- **引擎单测**：节点推进、或签、幂等 approve、reject、withdraw 取消未完成任务。
- **Feature 测试**：申请→按流程拆分多单→审批→授权（带 `expires_at`）；驳回不授权；到期回收任务；非审批人无权审批；不能申请已拥有 / 系统角色。

## 12. 默认假设（剩余可调整）

- 申请表单「角色」多选只列「未拥有、非系统」角色。
- 拆分后每单独立审批、互不影响；任一单被驳回，其他单不受影响。
- 到期回收粒度：小时级。
- 撤回只能整单撤（一次提交拆出的多单各自独立撤回）。
- 本期无分支/网关、无转交/加签/退回（会签/依次签已实现）。

## 13. 框架 API 查证结果 ✅

- scheduler 定时任务：`schedule.call(pub_async_fn).hourly()`（`scheduling.md`）。
- `BelongsToMany` 带 pivot 额外列：`#[join_row]` + `BelongsToMany<_, Membership>` + `joined!`（`model-relationships.md`）。
- JSON 数组列：`serde_json::Value`（`models.md`）。

## 14. 实现偏差说明

- 引擎落于 `src/actions/approval.rs`（状态机 + 审批人解析合一），非设计稿的 `src/approval/engine.rs` / `resolvers.rs`，贴合项目既有 `src/actions/` 约定。
- 授权落库：通过后只 `grant_roles` + 更新申请状态，未额外写 `workflow_record(grant)`；到期回收审计直接写 `AuditLog`（定时任务无 HTTP 请求上下文，无法走 `audit::record`）。
- 角色→流程映射放在「角色管理」（`roles.approval_workflow_id` + 表单「审批流程」选择），与流程配置解耦。
- seeder 内置 3 个示例非系统角色（运营/财务/编辑，各挂一个权限），避免「申请角色」下拉为空；默认流程放在 `rbac` seeder 内（未单独建 `approval_workflows` seeder）。
- 前端数据补齐：`approvals::show` 补 `my_task`（详情页审批按钮）、`approval_tasks::index` 返回 `ApprovalTaskView`（标题 + 应用 id）。
