import type { SelectOption } from '../types/admin';

const ACTION_LABELS: Record<string, string> = {
    'users.create': '创建用户',
    'users.update': '编辑用户',
    'users.delete': '删除用户',
    'users.bulk': '批量用户操作',
    'users.assign_roles': '分配用户角色',
    'users.toggle_status': '启用/禁用用户',
    'users.reset_password': '重置用户密码',
    'users.kick': '踢下线',
    'roles.create': '创建角色',
    'roles.update': '编辑角色',
    'roles.delete': '删除角色',
    'roles.assign_permissions': '分配角色权限',
    'permissions.create': '创建权限',
    'permissions.update': '编辑权限',
    'permissions.delete': '删除权限',
    'menus.create': '创建菜单',
    'menus.update': '编辑菜单',
    'menus.delete': '删除菜单',
    'enums.create': '创建枚举分组',
    'enums.update': '编辑枚举分组',
    'enums.delete': '删除枚举分组',
    'enums.value.create': '创建枚举值',
    'enums.value.update': '编辑枚举值',
    'enums.value.delete': '删除枚举值',
    'jobs.delete': '删除任务',
    'failed_jobs.delete': '删除失败任务',
};

export function actionLabel(action: string): string {
    return ACTION_LABELS[action] ?? action;
}

export const ACTION_OPTIONS: SelectOption[] = Object.entries(ACTION_LABELS).map(([value, label]) => ({
    value,
    label,
}));
