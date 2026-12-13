import { Link, router } from '@inertiajs/react';
import { Button, Tag } from 'antd';

import DataTable, { type Column } from '../../components/DataTable';
import AdminLayout from '../../layouts/AdminLayout';
import { APPROVAL_STATUS, durationLabel } from '../../lib/approval';
import { formatDate } from '../../lib/format';
import type { AuthPageProps } from '../../types';
import type { Paginated } from '../../types/admin';
import type { RoleApplication } from '../../types/approval';

interface Props extends AuthPageProps {
    applications: Paginated<RoleApplication>;
}

export default function ApprovalsIndex({ applications }: Props) {
    const columns: Column<RoleApplication>[] = [
        { key: 'id', label: '编号', render: (application) => application.id },
        {
            key: 'roles',
            label: '申请角色',
            render: (application) => `${application.role_ids.length} 个`,
        },
        {
            key: 'duration',
            label: '有效期',
            render: (application) => durationLabel(application.duration),
        },
        {
            key: 'status',
            label: '状态',
            render: (application) => {
                const status = APPROVAL_STATUS[application.status];
                return <Tag color={status.color}>{status.label}</Tag>;
            },
        },
        {
            key: 'created_at',
            label: '申请时间',
            render: (application) => formatDate(application.created_at),
        },
        {
            key: 'actions',
            label: '操作',
            render: (application) => <Link href={`/approvals/${application.id}`}>查看详情</Link>,
        },
    ];

    return (
        <AdminLayout title="我的申请">
            <div style={{ marginBottom: 16, display: 'flex', justifyContent: 'flex-end' }}>
                <Link href="/approvals/create">
                    <Button type="primary">发起申请</Button>
                </Link>
            </div>

            <DataTable
                rows={applications.data}
                columns={columns}
                pagination={{
                    current: applications.current_page,
                    pageSize: applications.per_page,
                    total: applications.total,
                    onChange: (page) =>
                        router.get('/approvals', { page }, { preserveState: true, preserveScroll: true }),
                }}
            />
        </AdminLayout>
    );
}
