import { Link, router, useForm } from '@inertiajs/react';
import { Alert, Button, Card, Form, Input, Popconfirm, Space, TreeSelect } from 'antd';
import { useMemo } from 'react';

import AdminLayout from '../../../layouts/AdminLayout';
import type { Permission } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    permission: Permission;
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

export default function PermissionsEdit({ permission, parentOptions }: Props) {
    const { data, setData, put, processing, errors } = useForm<PermissionForm>({
        name: permission.name,
        code: permission.code,
        parent_id: permission.parent_id ? String(permission.parent_id) : '',
        description: permission.description ?? '',
    });

    const treeData = useMemo(() => buildTreeSelectData(parentOptions), [parentOptions]);

    function submit() {
        put(`/admin/permissions/${permission.id}`);
    }

    return (
        <AdminLayout title="编辑权限">
            <Card style={{ maxWidth: 720 }}>
                {permission.is_system && (
                    <Alert type="warning" showIcon title="系统内置权限不可修改或删除。" style={{ marginBottom: 16 }} />
                )}

                <Form layout="vertical" onFinish={submit}>
                    <Form.Item label="权限名称" validateStatus={errors.name ? 'error' : undefined} help={errors.name}>
                        <Input
                            value={data.name}
                            disabled={permission.is_system}
                            onChange={(event) => setData('name', event.target.value)}
                        />
                    </Form.Item>
                    <Form.Item label="权限标识" validateStatus={errors.code ? 'error' : undefined} help={errors.code}>
                        <Input
                            value={data.code}
                            disabled={permission.is_system}
                            onChange={(event) => setData('code', event.target.value)}
                        />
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
                            disabled={permission.is_system}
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
                            disabled={permission.is_system}
                            onChange={(event) => setData('description', event.target.value)}
                        />
                    </Form.Item>
                    <Space wrap>
                        <Button type="primary" htmlType="submit" loading={processing} disabled={permission.is_system}>
                            保存
                        </Button>
                        <Link href="/admin/permissions">
                            <Button>返回</Button>
                        </Link>
                        {!permission.is_system && (
                            <Popconfirm
                                title="确认删除权限"
                                description={`确定删除权限 ${permission.code} 吗?`}
                                okText="删除"
                                okButtonProps={{ danger: true }}
                                onConfirm={() =>
                                    router.delete(`/admin/permissions/${permission.id}`, { preserveScroll: true })
                                }
                            >
                                <Button danger>删除权限</Button>
                            </Popconfirm>
                        )}
                    </Space>
                </Form>
            </Card>
        </AdminLayout>
    );
}
