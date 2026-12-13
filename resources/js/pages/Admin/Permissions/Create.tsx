import { Link, useForm } from '@inertiajs/react';
import { Button, Card, Form, Input, Space, TreeSelect } from 'antd';
import { useMemo } from 'react';

import AdminLayout from '../../../layouts/AdminLayout';
import type { Permission } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    parentOptions: Permission[];
}

interface PermissionForm {
    name: string;
    code: string;
    parent_id: string;
    description: string;
}

interface TreeSelectNode {
    value: string;
    title: string;
    children: TreeSelectNode[];
}

function buildTreeSelectData(permissions: Permission[]): TreeSelectNode[] {
    const nodes = new Map<number, TreeSelectNode>();

    for (const permission of permissions) {
        nodes.set(permission.id, { value: String(permission.id), title: permission.name, children: [] });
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

export default function PermissionsCreate({ parentOptions }: Props) {
    const { data, setData, post, processing, errors } = useForm<PermissionForm>({
        name: '',
        code: '',
        parent_id: '',
        description: '',
    });

    const treeData = useMemo(() => buildTreeSelectData(parentOptions), [parentOptions]);

    function submit() {
        post('/admin/permissions');
    }

    return (
        <AdminLayout title="新增权限">
            <Card style={{ maxWidth: 720 }}>
                <Form layout="vertical" onFinish={submit}>
                    <Form.Item label="权限名称" validateStatus={errors.name ? 'error' : undefined} help={errors.name}>
                        <Input value={data.name} onChange={(event) => setData('name', event.target.value)} />
                    </Form.Item>
                    <Form.Item label="权限标识" validateStatus={errors.code ? 'error' : undefined} help={errors.code}>
                        <Input value={data.code} onChange={(event) => setData('code', event.target.value)} />
                    </Form.Item>
                    <Form.Item
                        label="父权限"
                        validateStatus={errors.parent_id ? 'error' : undefined}
                        help={errors.parent_id}
                    >
                        <TreeSelect
                            value={data.parent_id}
                            onChange={(value) => setData('parent_id', value)}
                            treeData={[{ value: '', title: '无父级' }, ...treeData]}
                            treeDefaultExpandAll
                            showSearch={{ treeNodeFilterProp: 'title' }}
                            style={{ width: '100%' }}
                        />
                    </Form.Item>
                    <Form.Item
                        label="说明"
                        validateStatus={errors.description ? 'error' : undefined}
                        help={errors.description}
                    >
                        <Input.TextArea
                            rows={3}
                            value={data.description}
                            onChange={(event) => setData('description', event.target.value)}
                        />
                    </Form.Item>
                    <Space>
                        <Button type="primary" htmlType="submit" loading={processing}>
                            保存
                        </Button>
                        <Link href="/admin/permissions">
                            <Button>返回</Button>
                        </Link>
                    </Space>
                </Form>
            </Card>
        </AdminLayout>
    );
}
