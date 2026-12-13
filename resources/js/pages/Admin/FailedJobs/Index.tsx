import { Link, router, usePage } from '@inertiajs/react';
import { Popconfirm, Space, Tabs, Typography } from 'antd';

import DataTable, { type Column } from '../../../components/DataTable';
import SearchToolbar from '../../../components/SearchToolbar';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate } from '../../../lib/format';
import { can } from '../../../lib/permissions';
import type { FailedJob, ListFilters, Paginated } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    jobs: Paginated<FailedJob>;
    filters: ListFilters;
}

export default function FailedJobsIndex({ jobs, filters }: Props) {
    const permissions = usePage<AuthPageProps>().props.auth?.permissions ?? [];

    const columns: Column<FailedJob>[] = [
        { key: 'id', label: 'ID', render: (job) => `#${job.id}` },
        { key: 'job_id', label: '原任务 ID', render: (job) => job.job_id },
        { key: 'queue', label: '队列', render: (job) => job.queue },
        { key: 'connection', label: '连接', render: (job) => job.connection },
        { key: 'failed_at', label: '失败时间', render: (job) => formatDate(job.failed_at) },
        {
            key: 'actions',
            label: '操作',
            render: (job) => (
                <Space size="middle">
                    <Link href={`/admin/jobs/failed/${job.id}`}>详情</Link>
                    {can(permissions, 'jobs.delete') && (
                        <Popconfirm
                            title="确认删除失败任务"
                            okText="删除"
                            okButtonProps={{ danger: true }}
                            onConfirm={() => router.delete(`/admin/jobs/failed/${job.id}`, { preserveScroll: true })}
                        >
                            <Typography.Link type="danger">删除</Typography.Link>
                        </Popconfirm>
                    )}
                </Space>
            ),
        },
    ];

    return (
        <AdminLayout title="失败任务">
            <Tabs
                activeKey="/admin/jobs/failed"
                onChange={(key) => router.get(key, {}, { preserveState: true, preserveScroll: true })}
                items={[
                    { key: '/admin/jobs', label: '队列任务' },
                    { key: '/admin/jobs/failed', label: '失败任务' },
                ]}
                style={{ marginBottom: 16 }}
            />

            <div style={{ marginBottom: 16 }}>
                <SearchToolbar action="/admin/jobs/failed" filters={filters} placeholder="按队列或连接搜索" />
            </div>

            <DataTable
                rows={jobs.data}
                columns={columns}
                pagination={{
                    current: jobs.current_page,
                    pageSize: jobs.per_page,
                    total: jobs.total,
                    onChange: (page) =>
                        router.get(
                            '/admin/jobs/failed',
                            { ...filters, page },
                            { preserveState: true, preserveScroll: true },
                        ),
                }}
            />
        </AdminLayout>
    );
}
