import { Link, useForm } from '@inertiajs/react';
import { Button, Card, Form, Input, InputNumber, Space, Switch, TreeSelect } from 'antd';
import { useMemo } from 'react';

import IconPicker from '../../../components/IconPicker';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Menu, Permission } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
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

export default function MenusCreate({ parentOptions, permissionOptions }: Props) {
    const { data, setData, post, processing, errors } = useForm<MenuForm>({
        title: '',
        code: '',
        path: '',
        parent_id: '',
        permission_code: '',
        icon: '',
        sort_order: 0,
        is_visible: true,
    });

    const treeData = useMemo(() => buildTreeSelectData(parentOptions), [parentOptions]);
    const permissionTreeData = useMemo(() => buildPermissionTreeData(permissionOptions), [permissionOptions]);

    function submit() {
        post('/admin/menus');
    }

    return (
        <AdminLayout title="新增菜单">
            <Card style={{ maxWidth: 720 }}>
                <Form layout="vertical" onFinish={submit}>
                    <Form.Item label="菜单名称" validateStatus={errors.title ? 'error' : undefined} help={errors.title}>
                        <Input value={data.title} onChange={(event) => setData('title', event.target.value)} />
                    </Form.Item>
                    <Form.Item label="菜单标识" validateStatus={errors.code ? 'error' : undefined} help={errors.code}>
                        <Input value={data.code} onChange={(event) => setData('code', event.target.value)} />
                    </Form.Item>
                    <Form.Item label="路径" validateStatus={errors.path ? 'error' : undefined} help={errors.path}>
                        <Input value={data.path} onChange={(event) => setData('path', event.target.value)} />
                    </Form.Item>
                    <Form.Item
                        label="父菜单"
                        validateStatus={errors.parent_id ? 'error' : undefined}
                        help={errors.parent_id}
                    >
                        <TreeSelect
                            value={data.parent_id}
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
                            onChange={(value) => setData('permission_code', value)}
                            treeData={[{ value: '', title: '公开' }, ...permissionTreeData]}
                            showSearch={{ treeNodeFilterProp: 'title' }}
                            style={{ width: '100%' }}
                        />
                    </Form.Item>
                    <Form.Item label="图标" validateStatus={errors.icon ? 'error' : undefined} help={errors.icon}>
                        <IconPicker value={data.icon} onChange={(value) => setData('icon', value)} />
                    </Form.Item>
                    <Form.Item
                        label="排序"
                        validateStatus={errors.sort_order ? 'error' : undefined}
                        help={errors.sort_order}
                    >
                        <InputNumber
                            min={0}
                            value={data.sort_order}
                            onChange={(value) => setData('sort_order', value ?? 0)}
                        />
                    </Form.Item>
                    <Form.Item label="显示">
                        <Switch
                            checked={data.is_visible}
                            onChange={(value) => setData('is_visible', value)}
                            checkedChildren="显示"
                            unCheckedChildren="隐藏"
                        />
                    </Form.Item>
                    <Space>
                        <Button type="primary" htmlType="submit" loading={processing}>
                            保存
                        </Button>
                        <Link href="/admin/menus">
                            <Button>返回</Button>
                        </Link>
                    </Space>
                </Form>
            </Card>
        </AdminLayout>
    );
}
