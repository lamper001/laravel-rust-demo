import { Link, router } from '@inertiajs/react';

import DataTable, { type Column } from '../../../components/DataTable';
import SearchToolbar from '../../../components/SearchToolbar';
import StatusBadge from '../../../components/StatusBadge';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate } from '../../../lib/format';
import type { ListFilters, LoginLog, Paginated, SelectOption } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    logs: Paginated<LoginLog>;
    filters: ListFilters;
    eventOptions: SelectOption[];
}

export default function LoginLogsIndex({ logs, filters, eventOptions }: Props) {
    const eventLabel = (code: string) => eventOptions.find((option) => option.value === code)?.label ?? code;

    const columns: Column<LoginLog>[] = [
        { key: 'email', label: '邮箱', render: (log) => log.email },
        { key: 'event', label: '事件', render: (log) => eventLabel(log.event) },
        {
            key: 'successful',
            label: '结果',
            render: (log) => <StatusBadge active={log.successful} activeLabel="成功" inactiveLabel="失败" />,
        },
        { key: 'ip', label: 'IP', render: (log) => log.ip_address ?? '—' },
        { key: 'created_at', label: '时间', render: (log) => formatDate(log.created_at) },
        {
            key: 'actions',
            label: '操作',
            render: (log) => <Link href={`/admin/login-logs/${log.id}`}>详情</Link>,
        },
    ];

    return (
        <AdminLayout title="登录日志">
            <div style={{ marginBottom: 16 }}>
                <SearchToolbar
                    action="/admin/login-logs"
                    filters={filters}
                    placeholder="按邮箱或事件搜索"
                    filterName="event"
                    filterOptions={eventOptions}
                />
            </div>

            <DataTable
                rows={logs.data}
                columns={columns}
                pagination={{
                    current: logs.current_page,
                    pageSize: logs.per_page,
                    total: logs.total,
                    onChange: (page) =>
                        router.get(
                            '/admin/login-logs',
                            { ...filters, page },
                            { preserveState: true, preserveScroll: true },
                        ),
                }}
            />
        </AdminLayout>
    );
}
