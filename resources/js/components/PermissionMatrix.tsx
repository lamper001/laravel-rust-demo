import { Tree, Typography } from 'antd';
import type { TreeDataNode } from 'antd';
import { useMemo } from 'react';

import type { Permission } from '../types/admin';

interface Props {
    permissions: Permission[];
    selected: number[];
    onChange: (ids: number[]) => void;
    disabled?: boolean;
}

export default function PermissionMatrix({ permissions, selected, onChange, disabled = false }: Props) {
    const treeData = useMemo(() => buildTree(permissions), [permissions]);

    if (treeData.length === 0) {
        return <Typography.Text type="secondary">暂无权限</Typography.Text>;
    }

    return (
        <Tree
            checkable
            selectable={false}
            defaultExpandAll
            disabled={disabled}
            treeData={treeData}
            checkedKeys={selected}
            onCheck={(checked) => {
                const keys = Array.isArray(checked) ? checked : checked.checked;
                onChange(keys.map(Number));
            }}
        />
    );
}

function buildTree(permissions: Permission[]): TreeDataNode[] {
    const nodes = new Map<number, TreeDataNode>();

    for (const permission of permissions) {
        nodes.set(permission.id, { key: permission.id, title: renderTitle(permission), children: [] });
    }

    const roots: TreeDataNode[] = [];

    for (const permission of permissions) {
        const node = nodes.get(permission.id)!;
        const parent = permission.parent_id ? nodes.get(permission.parent_id) : undefined;

        if (parent) parent.children!.push(node);
        else roots.push(node);
    }

    return roots;
}

function renderTitle(permission: Permission) {
    return (
        <span>
            {permission.name}{' '}
            <Typography.Text type="secondary" style={{ fontSize: 12 }}>
                {permission.code}
            </Typography.Text>
        </span>
    );
}
