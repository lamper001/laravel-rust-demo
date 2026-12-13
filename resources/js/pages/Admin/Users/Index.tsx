import { Link, router, useForm, usePage } from '@inertiajs/react';
import { Button, Popconfirm, Space, Typography } from 'antd';
import { useState } from 'react';

import DataTable, { type Column } from '../../../components/DataTable';
import SearchToolbar from '../../../components/SearchToolbar';
import SelectionBar from '../../../components/SelectionBar';
import StatusBadge from '../../../components/StatusBadge';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate } from '../../../lib/format';
import { can } from '../../../lib/permissions';
import type { AdminUser, ListFilters, Paginated, SelectOption } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    users: Paginated<AdminUser>;
    filters: ListFilters;
    statusOptions: SelectOption[];
    onlineUserIds: number[];
}

export default function UsersIndex({ users, filters, statusOptions, onlineUserIds }: Props) {
    const permissions = usePage<AuthPageProps>().props.auth?.permissions ?? [];
    const currentUserId = usePage<AuthPageProps>().props.auth?.user?.id;
    const [selected, setSelected] = useState<number[]>([]);
    const bulk = useForm<{ ids: number[]; action: string }>({ ids: [], action: 'enable' });

    const statusLabel = (code: string) => statusOptions.find((option) => option.value === code)?.label ?? code;

    function runBulk(action: 'enable' | 'disable' | 'delete') {
        bulk.setData({ ids: selected, action });
        bulk.post('/admin/users/bulk', {
            preserveScroll: true,
            onSuccess: () => setSelected([]),
        });
    }

    function sortBy(key: string) {
        router.get(
            '/admin/users',
            {
                ...filters,
                sort: key,
                direction: filters.direction === 'asc' ? 'desc' : 'asc',
                page: 1,
            },
            { preserveState: true, preserveScroll: true },
        );
    }

    const columns: Column<AdminUser>[] = [
        {
            key: 'name',
            label: '姓名',
            sortable: true,
            render: (user) => <Link href={`/admin/users/${user.id}`}>{user.name}</Link>,
        },
        { key: 'email', label: '邮箱', sortable: true, render: (user) => user.email },
        { key: 'username', label: '用户名', sortable: true, render: (user) => user.username || '—' },
        {
            key: 'status',
            label: '状态',
            render: (user) => (
                <StatusBadge
                    active={user.is_active}
                    activeLabel={statusLabel('active')}
                    inactiveLabel={statusLabel('disabled')}
                />
            ),
        },
        {
            key: 'online',
            label: '是否在线',
            render: (user) => (
                <StatusBadge active={onlineUserIds.includes(user.id)} activeLabel="在线" inactiveLabel="离线" />
            ),
        },
        {
            key: 'roles',
            label: '角色',
            render: (user) => user.roles?.map((role) => role.name).join('、') || '—',
        },
        { key: 'created_at', label: '创建时间', render: (user) => formatDate(user.created_at) },
        {
            key: 'actions',
            label: '操作',
            render: (user) => (
                <Space size="middle">
                    <Link href={`/admin/users/${user.id}`}>详情</Link>
                    {can(permissions, 'users.update') && <Link href={`/admin/users/${user.id}/edit`}>编辑</Link>}
                    {can(permissions, 'users.kick') && onlineUserIds.includes(user.id) && user.id !== currentUserId && (
                        <Popconfirm
                            title="确认踢下线"
                            description="将强制该用户退出登录，确定继续吗？"
                            okText="踢下线"
                            okButtonProps={{ danger: true }}
                            onConfirm={() =>
                                router.delete(`/admin/users/${user.id}/sessions`, { preserveScroll: true })
                            }
                        >
                            <Typography.Link type="danger">踢下线</Typography.Link>
                        </Popconfirm>
                    )}
                    {can(permissions, 'users.delete') && !user.is_super_admin && (
                        <Popconfirm
                            title="确认删除用户"
                            description="删除后该用户将无法登录,确定继续吗?"
                            okText="删除"
                            okButtonProps={{ danger: true }}
                            onConfirm={() => router.delete(`/admin/users/${user.id}`, { preserveScroll: true })}
                        >
                            <Typography.Link type="danger">删除</Typography.Link>
                        </Popconfirm>
                    )}
                </Space>
            ),
        },
    ];

    return (
        <AdminLayout title="用户管理">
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
                    action="/admin/users"
                    filters={filters}
                    placeholder="按姓名、邮箱或用户名搜索"
                    sortOptions={[
                        { value: 'id', label: 'ID' },
                        { value: 'name', label: '姓名' },
                        { value: 'email', label: '邮箱' },
                        { value: 'username', label: '用户名' },
                    ]}
                    filterName="status"
                    filterOptions={statusOptions}
                />
                {can(permissions, 'users.create') && (
                    <Link href="/admin/users/create">
                        <Button type="primary">新增用户</Button>
                    </Link>
                )}
            </div>

            <SelectionBar
                count={selected.length}
                canToggle={can(permissions, 'users.toggle_status')}
                canDelete={can(permissions, 'users.delete') && can(permissions, 'users.bulk')}
                onAction={runBulk}
            />

            <DataTable
                rows={users.data}
                columns={columns}
                selected={selected}
                onSelectionChange={setSelected}
                sortKey={filters.sort}
                sortDirection={filters.direction}
                onSort={sortBy}
                pagination={{
                    current: users.current_page,
                    pageSize: users.per_page,
                    total: users.total,
                    onChange: (page) =>
                        router.get('/admin/users', { ...filters, page }, { preserveState: true, preserveScroll: true }),
                }}
            />
        </AdminLayout>
    );
}
