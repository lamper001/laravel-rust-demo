import { Link, router, usePage } from '@inertiajs/react';
import { Button, Popconfirm, Space, Tag, Typography } from 'antd';

import DataTable, { type Column } from '../../../components/DataTable';
import SearchToolbar from '../../../components/SearchToolbar';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate } from '../../../lib/format';
import { can } from '../../../lib/permissions';
import type { ListFilters, Paginated, Role } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    roles: Paginated<Role>;
    filters: ListFilters;
}

export default function RolesIndex({ roles, filters }: Props) {
    const permissions = usePage<AuthPageProps>().props.auth?.permissions ?? [];

    const columns: Column<Role>[] = [
        {
            key: 'name',
            label: '名称',
            render: (role) => <Typography.Text strong>{role.name}</Typography.Text>,
        },
        { key: 'code', label: '标识', render: (role) => role.code },
        { key: 'description', label: '说明', render: (role) => role.description ?? '—' },
        { key: 'created_at', label: '创建时间', render: (role) => formatDate(role.created_at) },
        {
            key: 'actions',
            label: '操作',
            render: (role) => (
                <Space size="middle">
                    {can(permissions, 'roles.update') && !role.is_system && (
                        <Link href={`/admin/roles/${role.id}/edit`}>编辑</Link>
                    )}
                    {can(permissions, 'roles.delete') && !role.is_system && (
                        <Popconfirm
                            title="确认删除角色"
                            description="删除角色会同时解除用户与该角色的关联,确定继续吗?"
                            okText="删除"
                            okButtonProps={{ danger: true }}
                            onConfirm={() => router.delete(`/admin/roles/${role.id}`, { preserveScroll: true })}
                        >
                            <Typography.Link type="danger">删除</Typography.Link>
                        </Popconfirm>
                    )}
                    {role.is_system && <Tag>系统内置</Tag>}
                </Space>
            ),
        },
    ];

    return (
        <AdminLayout title="角色管理">
            <div
                style={{
                    marginBottom: 16,
                    display: 'flex',
                    justifyContent: 'space-between',
                    alignItems: 'flex-start',
                    gap: 16,
                    flexWrap: 'wrap',
                }}
            >
                <SearchToolbar
                    action="/admin/roles"
                    filters={filters}
                    placeholder="按名称或标识搜索"
                    sortOptions={[
                        { value: 'id', label: 'ID' },
                        { value: 'name', label: '名称' },
                        { value: 'code', label: '标识' },
                    ]}
                />
                {can(permissions, 'roles.create') && (
                    <Link href="/admin/roles/create">
                        <Button type="primary">新增角色</Button>
                    </Link>
                )}
            </div>

            <DataTable
                rows={roles.data}
                columns={columns}
                pagination={{
                    current: roles.current_page,
                    pageSize: roles.per_page,
                    total: roles.total,
                    onChange: (page) =>
                        router.get('/admin/roles', { ...filters, page }, { preserveState: true, preserveScroll: true }),
                }}
            />
        </AdminLayout>
    );
}
