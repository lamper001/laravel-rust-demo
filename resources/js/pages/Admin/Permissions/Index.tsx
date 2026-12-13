import { Link, usePage } from '@inertiajs/react';
import { Button, Typography } from 'antd';

import PermissionTree from '../../../components/PermissionTree';
import AdminLayout from '../../../layouts/AdminLayout';
import { can } from '../../../lib/permissions';
import type { Permission } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    permissions: Permission[];
}

export default function PermissionsIndex({ permissions }: Props) {
    const authPermissions = usePage<AuthPageProps>().props.auth?.permissions ?? [];

    return (
        <AdminLayout title="权限管理">
            <div
                style={{
                    marginBottom: 16,
                    display: 'flex',
                    justifyContent: 'space-between',
                    alignItems: 'center',
                    gap: 16,
                }}
            >
                <Typography.Text type="secondary">权限按层级展示;父级权限会自动包含其所有子级权限。</Typography.Text>
                {can(authPermissions, 'permissions.create') && (
                    <Link href="/admin/permissions/create">
                        <Button type="primary">新增权限</Button>
                    </Link>
                )}
            </div>

            <PermissionTree
                permissions={permissions}
                canEdit={can(authPermissions, 'permissions.update')}
                canDelete={can(authPermissions, 'permissions.delete')}
            />
        </AdminLayout>
    );
}
