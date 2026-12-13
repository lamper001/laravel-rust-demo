import { Link, router, usePage } from '@inertiajs/react';
import { Popconfirm, Space, Tabs, Typography } from 'antd';

import DataTable, { type Column } from '../../../components/DataTable';
import SearchToolbar from '../../../components/SearchToolbar';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate } from '../../../lib/format';
import { can } from '../../../lib/permissions';
import type { Job, ListFilters, Paginated } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    jobs: Paginated<Job>;
    filters: ListFilters;
}

export default function JobsIndex({ jobs, filters }: Props) {
    const permissions = usePage<AuthPageProps>().props.auth?.permissions ?? [];

    const columns: Column<Job>[] = [
        { key: 'id', label: 'ID', render: (job) => `#${job.id}` },
        { key: 'queue', label: '队列', render: (job) => job.queue },
        { key: 'attempts', label: '尝试次数', render: (job) => job.attempts },
        { key: 'status', label: '状态', render: (job) => (job.reserved_at ? '处理中' : '待处理') },
        { key: 'created_at', label: '创建时间', render: (job) => formatDate(job.created_at) },
        {
            key: 'actions',
            label: '操作',
            render: (job) => (
                <Space size="middle">
                    <Link href={`/admin/jobs/${job.id}`}>详情</Link>
                    {can(permissions, 'jobs.delete') && (
                        <Popconfirm
                            title="确认删除任务"
                            okText="删除"
                            okButtonProps={{ danger: true }}
                            onConfirm={() => router.delete(`/admin/jobs/${job.id}`, { preserveScroll: true })}
                        >
                            <Typography.Link type="danger">删除</Typography.Link>
                        </Popconfirm>
                    )}
                </Space>
            ),
        },
    ];

    return (
        <AdminLayout title="任务队列">
            <Tabs
                activeKey="/admin/jobs"
                onChange={(key) => router.get(key, {}, { preserveState: true, preserveScroll: true })}
                items={[
                    { key: '/admin/jobs', label: '队列任务' },
                    { key: '/admin/jobs/failed', label: '失败任务' },
                ]}
                style={{ marginBottom: 16 }}
            />

            <div style={{ marginBottom: 16 }}>
                <SearchToolbar action="/admin/jobs" filters={filters} placeholder="按队列搜索" />
            </div>

            <DataTable
                rows={jobs.data}
                columns={columns}
                pagination={{
                    current: jobs.current_page,
                    pageSize: jobs.per_page,
                    total: jobs.total,
                    onChange: (page) =>
                        router.get('/admin/jobs', { ...filters, page }, { preserveState: true, preserveScroll: true }),
                }}
            />
        </AdminLayout>
    );
}
