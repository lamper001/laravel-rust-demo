export interface Role {
    id: number;
    name: string;
    code: string;
    description: string | null;
    is_system: boolean;
    approval_workflow_id: number | null;
    created_at: string;
    updated_at: string;
    permissions?: Permission[];
    join?: {
        expires_at: string | null;
    };
}

export interface Permission {
    id: number;
    parent_id: number | null;
    name: string;
    code: string;
    description: string | null;
    is_system: boolean;
    created_at: string;
    updated_at: string;
    children?: Permission[];
}

export interface Menu {
    id: number;
    parent_id: number | null;
    title: string;
    code: string;
    path: string;
    icon: string | null;
    sort_order: number;
    permission_code: string | null;
    is_visible: boolean;
    is_system: boolean;
    created_at: string;
    updated_at: string;
}

export interface EnumValue {
    id: number;
    group_id: number;
    code: string;
    label: string;
    sort_order: number;
    is_enabled: boolean;
    created_at: string;
    updated_at: string;
}

export interface EnumGroup {
    id: number;
    code: string;
    name: string;
    is_system: boolean;
    created_at: string;
    updated_at: string;
    values?: EnumValue[];
}

export interface Job {
    id: number;
    queue: string;
    payload: string;
    attempts: number;
    reserved_at: string | null;
    available_at: string;
    created_at: string;
}

export interface FailedJob {
    id: number;
    job_id: string;
    connection: string;
    queue: string;
    payload: string;
    error: string;
    failed_at: string;
}

export interface ScheduledTask {
    name: string;
    description: string;
    expression: string;
}

export interface CacheStore {
    name: string;
    is_default: boolean;
}

export interface CacheEntry {
    key: string;
    value: string;
}

export interface AdminUser {
    id: number;
    name: string;
    email: string;
    username: string | null;
    email_verified_at: string | null;
    is_active: boolean;
    is_super_admin: boolean;
    last_login_at: string | null;
    created_at: string;
    updated_at: string;
    roles?: Role[];
}

export interface AuditLog {
    id: number;
    user_id: number | null;
    user_name: string | null;
    action: string;
    method: string | null;
    path: string | null;
    params: string | null;
    request_id: string | null;
    target_type: string | null;
    target_id: string | null;
    description: string;
    ip_address: string | null;
    user_agent: string | null;
    created_at: string;
    updated_at: string;
}

export interface LoginLog {
    id: number;
    user_id: number | null;
    user_name: string | null;
    email: string;
    event: string;
    successful: boolean;
    ip_address: string | null;
    user_agent: string | null;
    created_at: string;
    updated_at: string;
}

export interface PaginationLink {
    url: string | null;
    label: string;
    active: boolean;
    page?: number | null;
}

export interface Paginated<T> {
    current_page: number;
    data: T[];
    first_page_url: string | null;
    from: number | null;
    last_page: number;
    last_page_url: string | null;
    links: PaginationLink[];
    next_page_url: string | null;
    path: string;
    per_page: number;
    prev_page_url: string | null;
    to: number | null;
    total: number;
}

export interface ListFilters {
    search?: string | null;
    sort?: string | null;
    direction?: string | null;
    action?: string | null;
    event?: string | null;
    status?: string | null;
    page: number;
}

export interface AdminStats {
    users: number;
    roles: number;
    permissions: number;
    menus: number;
}

export interface SelectOption {
    value: string;
    label: string;
}
