import { Link, usePage } from '@inertiajs/react';
import { Button, Typography } from 'antd';

import MenuTree from '../../../components/MenuTree';
import AdminLayout from '../../../layouts/AdminLayout';
import { can } from '../../../lib/permissions';
import type { Menu } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    menus: Menu[];
}

export default function MenusIndex({ menus }: Props) {
    const permissions = usePage<AuthPageProps>().props.auth?.permissions ?? [];

    return (
        <AdminLayout title="菜单管理">
            <div
                style={{
                    marginBottom: 16,
                    display: 'flex',
                    justifyContent: 'space-between',
                    alignItems: 'center',
                    gap: 16,
                }}
            >
                <Typography.Text type="secondary">菜单按层级、排序和权限码展示;系统内置菜单受保护。</Typography.Text>
                {can(permissions, 'menus.create') && (
                    <Link href="/admin/menus/create">
                        <Button type="primary">新增菜单</Button>
                    </Link>
                )}
            </div>

            <MenuTree
                menus={menus}
                canEdit={can(permissions, 'menus.update')}
                canDelete={can(permissions, 'menus.delete')}
            />
        </AdminLayout>
    );
}
