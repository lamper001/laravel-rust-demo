import { Link, router } from '@inertiajs/react';
import { Button, Popconfirm, Space, Tag, Typography } from 'antd';

import DataTable, { type Column } from '../../../components/DataTable';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate } from '../../../lib/format';
import type { AuthPageProps } from '../../../types';
import type { WorkflowDefinition } from '../../../types/approval';

interface Props extends AuthPageProps {
    workflows: WorkflowDefinition[];
}

export default function WorkflowsIndex({ workflows }: Props) {
    const columns: Column<WorkflowDefinition>[] = [
        {
            key: 'name',
            label: '名称',
            render: (workflow) => <Typography.Text strong>{workflow.name}</Typography.Text>,
        },
        { key: 'code', label: '标识', render: (workflow) => workflow.code },
        { key: 'description', label: '说明', render: (workflow) => workflow.description ?? '—' },
        {
            key: 'is_active',
            label: '状态',
            render: (workflow) => (
                <Tag color={workflow.is_active ? 'success' : 'default'}>{workflow.is_active ? '启用' : '停用'}</Tag>
            ),
        },
        { key: 'created_at', label: '创建时间', render: (workflow) => formatDate(workflow.created_at) },
        {
            key: 'actions',
            label: '操作',
            render: (workflow) => (
                <Space size="middle">
                    <Link href={`/admin/workflows/${workflow.id}/edit`}>编辑</Link>
                    <Popconfirm
                        title="确认删除流程"
                        description="删除后不可恢复，确定继续吗?"
                        okText="删除"
                        okButtonProps={{ danger: true }}
                        onConfirm={() => router.delete(`/admin/workflows/${workflow.id}`, { preserveScroll: true })}
                    >
                        <Typography.Link type="danger">删除</Typography.Link>
                    </Popconfirm>
                </Space>
            ),
        },
    ];

    return (
        <AdminLayout title="流程配置">
            <div style={{ marginBottom: 16, display: 'flex', justifyContent: 'flex-end' }}>
                <Link href="/admin/workflows/create">
                    <Button type="primary">新增流程</Button>
                </Link>
            </div>

            <DataTable rows={workflows} columns={columns} />
        </AdminLayout>
    );
}
