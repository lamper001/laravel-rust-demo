import { Link, router, usePage } from '@inertiajs/react';
import { Button, Popconfirm, Space, Typography } from 'antd';

import DataTable, { type Column } from '../../../components/DataTable';
import AdminLayout from '../../../layouts/AdminLayout';
import { can } from '../../../lib/permissions';
import type { EnumGroup } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    groups: EnumGroup[];
}

export default function EnumsIndex({ groups }: Props) {
    const permissions = usePage<AuthPageProps>().props.auth?.permissions ?? [];

    const columns: Column<EnumGroup>[] = [
        {
            key: 'name',
            label: '名称',
            render: (group) => <Link href={`/admin/enums/${group.id}/edit`}>{group.name}</Link>,
        },
        { key: 'code', label: '标识', render: (group) => group.code },
        { key: 'count', label: '枚举值数量', render: (group) => group.values?.length ?? 0 },
        { key: 'system', label: '类型', render: (group) => (group.is_system ? '系统' : '自定义') },
        {
            key: 'actions',
            label: '操作',
            render: (group) => (
                <Space size="middle">
                    <Link href={`/admin/enums/${group.id}/edit`}>编辑</Link>
                    {can(permissions, 'enums.delete') && !group.is_system && (
                        <Popconfirm
                            title="确认删除枚举"
                            description="删除后其下所有枚举值也会一并删除,确定继续吗?"
                            okText="删除"
                            okButtonProps={{ danger: true }}
                            onConfirm={() => router.delete(`/admin/enums/${group.id}`, { preserveScroll: true })}
                        >
                            <Typography.Link type="danger">删除</Typography.Link>
                        </Popconfirm>
                    )}
                </Space>
            ),
        },
    ];

    return (
        <AdminLayout title="枚举管理">
            <div
                style={{
                    marginBottom: 16,
                    display: 'flex',
                    justifyContent: 'space-between',
                    alignItems: 'center',
                    gap: 16,
                }}
            >
                <Typography.Text type="secondary">业务枚举字典,供代码与表单统一取用。</Typography.Text>
                {can(permissions, 'enums.create') && (
                    <Link href="/admin/enums/create">
                        <Button type="primary">新增枚举</Button>
                    </Link>
                )}
            </div>

            <DataTable rows={groups} columns={columns} empty="暂无枚举" />
        </AdminLayout>
    );
}
