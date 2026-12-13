import type { ApprovalStatus, Duration, TaskStatus, UserOption } from '../types/approval';

export function userOptionLabel(user: UserOption): string {
    return user.username ? `${user.username}(${user.name})` : user.name;
}

export const DURATION_OPTIONS: { value: Duration; label: string }[] = [
    { value: 'month1', label: '1个月' },
    { value: 'month3', label: '3个月' },
    { value: 'half_year', label: '半年' },
    { value: 'year', label: '1年' },
];

export function durationLabel(duration: Duration): string {
    return DURATION_OPTIONS.find((option) => option.value === duration)?.label ?? duration;
}

export const APPROVAL_STATUS: Record<ApprovalStatus, { label: string; color: string }> = {
    pending: { label: '审批中', color: 'processing' },
    approved: { label: '已通过', color: 'success' },
    rejected: { label: '已驳回', color: 'error' },
    withdrawn: { label: '已撤回', color: 'default' },
};

export const TASK_STATUS: Record<TaskStatus, { label: string; color: string }> = {
    pending: { label: '待处理', color: 'processing' },
    approved: { label: '已同意', color: 'success' },
    rejected: { label: '已驳回', color: 'error' },
    cancelled: { label: '已取消', color: 'default' },
    transferred: { label: '已转交', color: 'warning' },
};

export const RECORD_ACTION_LABELS: Record<string, string> = {
    submit: '提交申请',
    approve: '审批通过',
    reject: '驳回',
    withdraw: '撤回',
    transfer: '转交',
    add: '加签',
};
