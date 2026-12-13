import { Link, router } from '@inertiajs/react';

import DataTable, { type Column } from '../../../components/DataTable';
import SearchToolbar from '../../../components/SearchToolbar';
import AdminLayout from '../../../layouts/AdminLayout';
import { ACTION_OPTIONS, actionLabel } from '../../../lib/audit';
import { formatDate } from '../../../lib/format';
import type { AuditLog, ListFilters, Paginated } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    logs: Paginated<AuditLog>;
    filters: ListFilters;
}

export default function AuditLogsIndex({ logs, filters }: Props) {
    const columns: Column<AuditLog>[] = [
        { key: 'action', label: '操作', render: (log) => actionLabel(log.action) },
        { key: 'description', label: '摘要', render: (log) => log.description },
        {
            key: 'user',
            label: '操作人',
            render: (log) => log.user_name ?? (log.user_id != null ? `#${log.user_id}` : '—'),
        },
        { key: 'ip', label: 'IP', render: (log) => log.ip_address ?? '—' },
        { key: 'created_at', label: '时间', render: (log) => formatDate(log.created_at) },
        {
            key: 'actions',
            label: '操作',
            render: (log) => <Link href={`/admin/audit-logs/${log.id}`}>详情</Link>,
        },
    ];

    return (
        <AdminLayout title="操作日志">
            <div style={{ marginBottom: 16 }}>
                <SearchToolbar
                    action="/admin/audit-logs"
                    filters={filters}
                    placeholder="按操作或摘要搜索"
                    filterName="action"
                    filterOptions={ACTION_OPTIONS}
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
                            '/admin/audit-logs',
                            { ...filters, page },
                            { preserveState: true, preserveScroll: true },
                        ),
                }}
            />
        </AdminLayout>
    );
}
