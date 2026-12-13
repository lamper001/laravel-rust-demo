import { Link, usePage } from '@inertiajs/react';
import { Button, Card, Descriptions, Flex, Space } from 'antd';

import StatusBadge from '../../../components/StatusBadge';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate } from '../../../lib/format';
import { can } from '../../../lib/permissions';
import type { AdminUser, SelectOption } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    user: AdminUser;
    statusOptions: SelectOption[];
}

export default function UsersShow({ user, statusOptions }: Props) {
    const permissions = usePage<AuthPageProps>().props.auth?.permissions ?? [];
    const statusLabel = (code: string) => statusOptions.find((option) => option.value === code)?.label ?? code;

    return (
        <AdminLayout title="用户详情">
            <Card style={{ maxWidth: 720 }}>
                <Descriptions
                    bordered
                    column={2}
                    items={[
                        { key: 'name', label: '姓名', children: user.name },
                        { key: 'email', label: '邮箱', children: user.email },
                        { key: 'username', label: '用户名', children: user.username || '—' },
                        {
                            key: 'status',
                            label: '状态',
                            children: (
                                <StatusBadge
                                    active={user.is_active}
                                    activeLabel={statusLabel('active')}
                                    inactiveLabel={statusLabel('disabled')}
                                />
                            ),
                        },
                        { key: 'super', label: '超级管理员', children: user.is_super_admin ? '是' : '否' },
                        { key: 'last_login', label: '最后登录', children: formatDate(user.last_login_at) },
                        { key: 'created_at', label: '创建时间', children: formatDate(user.created_at) },
                        {
                            key: 'roles',
                            label: '角色',
                            children: user.roles?.length ? (
                                <Flex vertical gap={2}>
                                    {user.roles.map((role) => (
                                        <div key={role.id}>
                                            {role.name}
                                            <span style={{ color: '#999' }}>
                                                （
                                                {role.join?.expires_at
                                                    ? `至 ${formatDate(role.join.expires_at)}`
                                                    : '永久'}
                                                ）
                                            </span>
                                        </div>
                                    ))}
                                </Flex>
                            ) : (
                                '—'
                            ),
                        },
                    ]}
                />
                <Space style={{ marginTop: 16 }}>
                    <Link href="/admin/users">
                        <Button>返回</Button>
                    </Link>
                    {can(permissions, 'users.update') && (
                        <Link href={`/admin/users/${user.id}/edit`}>
                            <Button type="primary">编辑</Button>
                        </Link>
                    )}
                </Space>
            </Card>
        </AdminLayout>
    );
}
