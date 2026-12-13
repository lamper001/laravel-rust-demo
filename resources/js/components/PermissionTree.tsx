import { Link, router } from '@inertiajs/react';
import { Button, Popconfirm, Space, Tag, Tree, Typography } from 'antd';
import type { TreeDataNode } from 'antd';
import { useMemo } from 'react';

import type { Permission } from '../types/admin';

interface Props {
    permissions: Permission[];
    canEdit: boolean;
    canDelete: boolean;
}

export default function PermissionTree({ permissions, canEdit, canDelete }: Props) {
    const treeData = useMemo(() => buildTree(permissions, canEdit, canDelete), [permissions, canEdit, canDelete]);

    if (treeData.length === 0) {
        return <Typography.Text type="secondary">暂无权限</Typography.Text>;
    }

    return <Tree showLine defaultExpandAll blockNode treeData={treeData} />;
}

function buildTree(permissions: Permission[], canEdit: boolean, canDelete: boolean): TreeDataNode[] {
    const nodes = new Map<number, TreeDataNode>();

    for (const permission of permissions) {
        nodes.set(permission.id, { key: permission.id, children: [] });
    }

    const roots: TreeDataNode[] = [];

    for (const permission of permissions) {
        const node = nodes.get(permission.id)!;
        node.title = renderTitle(permission, canEdit, canDelete);

        const parent = permission.parent_id ? nodes.get(permission.parent_id) : undefined;
        if (parent) parent.children!.push(node);
        else roots.push(node);
    }

    return roots;
}

function renderTitle(permission: Permission, canEdit: boolean, canDelete: boolean) {
    return (
        <Space wrap size="small">
            <Typography.Text strong>{permission.name}</Typography.Text>
            <Typography.Text type="secondary" style={{ fontSize: 12 }}>
                {permission.code}
            </Typography.Text>
            {permission.description && (
                <Typography.Text type="secondary" style={{ fontSize: 12 }}>
                    {permission.description}
                </Typography.Text>
            )}
            {permission.is_system && <Tag>系统内置</Tag>}
            {canEdit && !permission.is_system && <Link href={`/admin/permissions/${permission.id}/edit`}>编辑</Link>}
            {canDelete && !permission.is_system && (
                <Popconfirm
                    title="确认删除权限"
                    description="删除权限会同时解除角色与该权限的关联,确定继续吗?"
                    okText="删除"
                    okButtonProps={{ danger: true }}
                    onConfirm={() => router.delete(`/admin/permissions/${permission.id}`, { preserveScroll: true })}
                >
                    <Button type="link" danger size="small" style={{ padding: 0 }}>
                        删除
                    </Button>
                </Popconfirm>
            )}
        </Space>
    );
}
