export type ApprovalStatus = 'pending' | 'approved' | 'rejected' | 'withdrawn';
export type TaskStatus = 'pending' | 'approved' | 'rejected' | 'cancelled' | 'transferred';
export type Duration = 'month1' | 'month3' | 'half_year' | 'year';

export interface RoleApplication {
    id: number;
    applicant_id: number;
    role_ids: number[];
    duration: Duration;
    expires_at: string;
    reason: string;
    status: ApprovalStatus;
    workflow_instance_id: number | null;
    created_at: string;
    updated_at: string;
}

export interface WorkflowInstance {
    id: number;
    workflow_definition_id: number;
    subject_type: string;
    subject_id: number;
    title: string;
    status: ApprovalStatus;
    current_node_id: number | null;
    initiator_id: number;
    created_at: string;
    updated_at: string;
}

export interface WorkflowRecord {
    id: number;
    workflow_instance_id: number;
    workflow_node_id: number | null;
    operator_id: number;
    action: string;
    comment: string | null;
    created_at: string;
}

export interface RecordView {
    id: number;
    operator_name: string;
    action: string;
    comment: string | null;
    created_at: string;
}

export type NodeStatus = 'done' | 'current' | 'pending' | 'rejected';

export interface NodeProgressView {
    id: number;
    name: string;
    status: NodeStatus;
    records: RecordView[];
    assignees: string[];
}

export interface PendingNodeView {
    name: string;
    assignees: string[];
}

export interface UserOption {
    id: number;
    name: string;
    username: string | null;
}

export interface DashboardTask {
    id: number;
    title: string;
    application_id: number;
    created_at: string;
}

export interface WorkflowTask {
    id: number;
    workflow_instance_id: number;
    workflow_node_id: number;
    assignee_id: number;
    status: TaskStatus;
    action: string | null;
    comment: string | null;
    acted_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface ApprovalTaskView {
    id: number;
    status: TaskStatus;
    comment: string | null;
    acted_at: string | null;
    created_at: string;
    application_id: number;
    title: string;
}

export type NodeApproverType = 'super_admin' | 'permission' | 'role' | 'user';
export type SignType = 'any' | 'all' | 'sequential';

export interface WorkflowDefinition {
    id: number;
    name: string;
    code: string;
    description: string | null;
    is_active: boolean;
    created_at: string;
    updated_at: string;
}

export interface WorkflowNode {
    id: number;
    workflow_definition_id: number;
    name: string;
    sort_order: number;
    approver_type: NodeApproverType;
    approver_value: string | null;
    sign_type: SignType;
    created_at: string;
    updated_at: string;
}
