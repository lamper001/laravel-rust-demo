import { Link, router, useForm } from '@inertiajs/react';
import { Alert, Button, Card, Form, Input, Popconfirm, Select, Space } from 'antd';

import PermissionMatrix from '../../../components/PermissionMatrix';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Permission, Role } from '../../../types/admin';
import type { WorkflowDefinition } from '../../../types/approval';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    role: Role;
    permissions: Permission[];
    workflows: WorkflowDefinition[];
}

interface RoleForm {
    name: string;
    code: string;
    description: string;
    approval_workflow_id: number | null;
    permission_ids: number[];
}

export default function RolesEdit({ role, permissions, workflows }: Props) {
    const { data, setData, put, processing, errors } = useForm<RoleForm>({
        name: role.name,
        code: role.code,
        description: role.description ?? '',
        approval_workflow_id: role.approval_workflow_id ?? null,
        permission_ids: role.permissions?.map((permission) => permission.id) ?? [],
    });

    function submit() {
        put(`/admin/roles/${role.id}`);
    }

    return (
        <AdminLayout title="编辑角色">
            <Card style={{ maxWidth: 960 }}>
                {role.is_system && (
                    <Alert type="warning" showIcon title="系统内置角色不可修改或删除。" style={{ marginBottom: 16 }} />
                )}

                <Form layout="vertical" onFinish={submit}>
                    <Form.Item label="角色名称" validateStatus={errors.name ? 'error' : undefined} help={errors.name}>
                        <Input
                            value={data.name}
                            disabled={role.is_system}
                            onChange={(event) => setData('name', event.target.value)}
                        />
                    </Form.Item>
                    <Form.Item label="角色标识" validateStatus={errors.code ? 'error' : undefined} help={errors.code}>
                        <Input
                            value={data.code}
                            disabled={role.is_system}
                            onChange={(event) => setData('code', event.target.value)}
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
                            disabled={role.is_system}
                            onChange={(event) => setData('description', event.target.value)}
                        />
                    </Form.Item>
                    <Form.Item label="审批流程" help="角色被申请时使用的审批流程，留空则使用默认流程">
                        <Select
                            allowClear
                            placeholder="使用默认流程"
                            value={data.approval_workflow_id ?? undefined}
                            onChange={(value) => setData('approval_workflow_id', value ?? null)}
                            options={workflows.map((workflow) => ({ value: workflow.id, label: workflow.name }))}
                            disabled={role.is_system}
                        />
                    </Form.Item>
                    <Form.Item
                        label="权限"
                        validateStatus={errors.permission_ids ? 'error' : undefined}
                        help={errors.permission_ids}
                    >
                        <PermissionMatrix
                            permissions={permissions}
                            selected={data.permission_ids}
                            onChange={(ids) => setData('permission_ids', ids)}
                            disabled={role.is_system}
                        />
                    </Form.Item>
                    <Space wrap>
                        <Button type="primary" htmlType="submit" loading={processing} disabled={role.is_system}>
                            保存
                        </Button>
                        <Link href="/admin/roles">
                            <Button>返回</Button>
                        </Link>
                        {!role.is_system && (
                            <Popconfirm
                                title="确认删除角色"
                                description={`确定删除角色 ${role.name} 吗?`}
                                okText="删除"
                                okButtonProps={{ danger: true }}
                                onConfirm={() => router.delete(`/admin/roles/${role.id}`, { preserveScroll: true })}
                            >
                                <Button danger>删除角色</Button>
                            </Popconfirm>
                        )}
                    </Space>
                </Form>
            </Card>
        </AdminLayout>
    );
}
