import { Link, router, useForm } from '@inertiajs/react';
import { Alert, Button, Card, Form, Input, InputNumber, Popconfirm, Space, Switch, TreeSelect } from 'antd';
import { useMemo } from 'react';

import IconPicker from '../../../components/IconPicker';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Menu, Permission } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    menu: Menu;
    parentOptions: Menu[];
    permissionOptions: Permission[];
}

interface MenuForm {
    title: string;
    code: string;
    path: string;
    parent_id: string;
    permission_code: string;
    icon: string;
    sort_order: number;
    is_visible: boolean;
}

interface TreeSelectNode {
    value: string;
    title: string;
    children: TreeSelectNode[];
}

function buildTreeSelectData(menus: Menu[]): TreeSelectNode[] {
    const nodes = new Map<number, TreeSelectNode>();

    for (const menu of menus) {
        nodes.set(menu.id, { value: String(menu.id), title: menu.title, children: [] });
    }

    const roots: TreeSelectNode[] = [];

    for (const menu of menus) {
        const node = nodes.get(menu.id)!;
        const parent = menu.parent_id ? nodes.get(menu.parent_id) : undefined;

        if (parent) parent.children.push(node);
        else roots.push(node);
    }

    return roots;
}

function buildPermissionTreeData(permissions: Permission[]): TreeSelectNode[] {
    const nodes = new Map<number, TreeSelectNode>();

    for (const permission of permissions) {
        nodes.set(permission.id, {
            value: permission.code,
            title: `${permission.name}（${permission.code}）`,
            children: [],
        });
    }

    const roots: TreeSelectNode[] = [];

    for (const permission of permissions) {
        const node = nodes.get(permission.id)!;
        const parent = permission.parent_id ? nodes.get(permission.parent_id) : undefined;

        if (parent) parent.children.push(node);
        else roots.push(node);
    }

    return roots;
}

export default function MenusEdit({ menu, parentOptions, permissionOptions }: Props) {
    const { data, setData, put, processing, errors } = useForm<MenuForm>({
        title: menu.title,
        code: menu.code,
        path: menu.path,
        parent_id: menu.parent_id ? String(menu.parent_id) : '',
        permission_code: menu.permission_code ?? '',
        icon: menu.icon ?? '',
        sort_order: menu.sort_order,
        is_visible: menu.is_visible,
    });

    const treeData = useMemo(() => buildTreeSelectData(parentOptions), [parentOptions]);
    const permissionTreeData = useMemo(() => buildPermissionTreeData(permissionOptions), [permissionOptions]);

    function submit() {
        put(`/admin/menus/${menu.id}`);
    }

    return (
        <AdminLayout title="编辑菜单">
            <Card style={{ maxWidth: 720 }}>
                {menu.is_system && (
                    <Alert type="warning" showIcon title="系统内置菜单不可修改或删除。" style={{ marginBottom: 16 }} />
                )}

                <Form layout="vertical" onFinish={submit}>
                    <Form.Item label="菜单名称" validateStatus={errors.title ? 'error' : undefined} help={errors.title}>
                        <Input
                            value={data.title}
                            disabled={menu.is_system}
                            onChange={(event) => setData('title', event.target.value)}
                        />
                    </Form.Item>
                    <Form.Item label="菜单标识" validateStatus={errors.code ? 'error' : undefined} help={errors.code}>
                        <Input
                            value={data.code}
                            disabled={menu.is_system}
                            onChange={(event) => setData('code', event.target.value)}
                        />
                    </Form.Item>
                    <Form.Item label="路径" validateStatus={errors.path ? 'error' : undefined} help={errors.path}>
                        <Input
                            value={data.path}
                            disabled={menu.is_system}
                            onChange={(event) => setData('path', event.target.value)}
                        />
                    </Form.Item>
                    <Form.Item
                        label="父菜单"
                        validateStatus={errors.parent_id ? 'error' : undefined}
                        help={errors.parent_id}
                    >
                        <TreeSelect
                            value={data.parent_id}
                            disabled={menu.is_system}
                            onChange={(value) => setData('parent_id', value)}
                            treeData={[{ value: '', title: '顶层菜单' }, ...treeData]}
                            showSearch={{ treeNodeFilterProp: 'title' }}
                            style={{ width: '100%' }}
                        />
                    </Form.Item>
                    <Form.Item
                        label="权限码"
                        validateStatus={errors.permission_code ? 'error' : undefined}
                        help={errors.permission_code}
                    >
                        <TreeSelect
                            value={data.permission_code}
                            disabled={menu.is_system}
                            onChange={(value) => setData('permission_code', value)}
                            treeData={[{ value: '', title: '公开' }, ...permissionTreeData]}
                            showSearch={{ treeNodeFilterProp: 'title' }}
                            style={{ width: '100%' }}
                        />
                    </Form.Item>
                    <Form.Item label="图标" validateStatus={errors.icon ? 'error' : undefined} help={errors.icon}>
                        <IconPicker
                            value={data.icon}
                            onChange={(value) => setData('icon', value)}
                            disabled={menu.is_system}
                        />
                    </Form.Item>
                    <Form.Item
                        label="排序"
                        validateStatus={errors.sort_order ? 'error' : undefined}
                        help={errors.sort_order}
                    >
                        <InputNumber
                            min={0}
                            value={data.sort_order}
                            disabled={menu.is_system}
                            onChange={(value) => setData('sort_order', value ?? 0)}
                        />
                    </Form.Item>
                    <Form.Item label="显示">
                        <Switch
                            checked={data.is_visible}
                            disabled={menu.is_system}
                            onChange={(value) => setData('is_visible', value)}
                            checkedChildren="显示"
                            unCheckedChildren="隐藏"
                        />
                    </Form.Item>
                    <Space wrap>
                        <Button type="primary" htmlType="submit" loading={processing} disabled={menu.is_system}>
                            保存
                        </Button>
                        <Link href="/admin/menus">
                            <Button>返回</Button>
                        </Link>
                        {!menu.is_system && (
                            <Popconfirm
                                title="确认删除菜单"
                                description={`确定删除菜单 ${menu.title} 吗?`}
                                okText="删除"
                                okButtonProps={{ danger: true }}
                                onConfirm={() => router.delete(`/admin/menus/${menu.id}`, { preserveScroll: true })}
                            >
                                <Button danger>删除菜单</Button>
                            </Popconfirm>
                        )}
                    </Space>
                </Form>
            </Card>
        </AdminLayout>
    );
}
