import { Link, router } from '@inertiajs/react';
import { Button, Popconfirm, Space, Tag, Tree, Typography } from 'antd';
import type { TreeDataNode } from 'antd';
import { useMemo } from 'react';

import StatusBadge from './StatusBadge';
import type { Menu } from '../types/admin';

interface Props {
    menus: Menu[];
    canEdit: boolean;
    canDelete: boolean;
}

export default function MenuTree({ menus, canEdit, canDelete }: Props) {
    const treeData = useMemo(() => buildTree(menus, canEdit, canDelete), [menus, canEdit, canDelete]);

    if (treeData.length === 0) {
        return <Typography.Text type="secondary">暂无菜单</Typography.Text>;
    }

    return <Tree showLine defaultExpandAll blockNode treeData={treeData} />;
}

function buildTree(menus: Menu[], canEdit: boolean, canDelete: boolean): TreeDataNode[] {
    const nodes = new Map<number, TreeDataNode>();

    for (const menu of menus) {
        nodes.set(menu.id, { key: menu.id, children: [] });
    }

    const roots: TreeDataNode[] = [];

    for (const menu of menus) {
        const node = nodes.get(menu.id)!;
        node.title = renderTitle(menu, canEdit, canDelete);

        const parent = menu.parent_id ? nodes.get(menu.parent_id) : undefined;
        if (parent) parent.children!.push(node);
        else roots.push(node);
    }

    return roots;
}

function renderTitle(menu: Menu, canEdit: boolean, canDelete: boolean) {
    return (
        <Space wrap size="small">
            <Typography.Text strong>{menu.title}</Typography.Text>
            <Typography.Text type="secondary" style={{ fontSize: 12 }}>
                {menu.code}
            </Typography.Text>
            <Typography.Text type="secondary" style={{ fontSize: 12 }}>
                {menu.path}
            </Typography.Text>
            {menu.permission_code && <Tag>{menu.permission_code}</Tag>}
            <StatusBadge active={menu.is_visible} activeLabel="显示" inactiveLabel="隐藏" />
            {menu.is_system && (
                <Typography.Text type="secondary" style={{ fontSize: 12 }}>
                    系统
                </Typography.Text>
            )}
            {canEdit && !menu.is_system && <Link href={`/admin/menus/${menu.id}/edit`}>编辑</Link>}
            {canDelete && !menu.is_system && (
                <Popconfirm
                    title="确认删除菜单"
                    description="删除菜单后其子菜单会自动提升为顶层菜单,确定继续吗?"
                    okText="删除"
                    okButtonProps={{ danger: true }}
                    onConfirm={() => router.delete(`/admin/menus/${menu.id}`, { preserveScroll: true })}
                >
                    <Button type="link" danger size="small" style={{ padding: 0 }}>
                        删除
                    </Button>
                </Popconfirm>
            )}
        </Space>
    );
}
