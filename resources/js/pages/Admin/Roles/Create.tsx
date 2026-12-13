import { Link, useForm } from '@inertiajs/react';
import { Button, Card, Form, Input, Select, Space } from 'antd';

import PermissionMatrix from '../../../components/PermissionMatrix';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Permission } from '../../../types/admin';
import type { WorkflowDefinition } from '../../../types/approval';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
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

export default function RolesCreate({ permissions, workflows }: Props) {
    const { data, setData, post, processing, errors } = useForm<RoleForm>({
        name: '',
        code: '',
        description: '',
        approval_workflow_id: null,
        permission_ids: [],
    });

    function submit() {
        post('/admin/roles');
    }

    return (
        <AdminLayout title="新增角色">
            <Card style={{ maxWidth: 960 }}>
                <Form layout="vertical" onFinish={submit}>
                    <Form.Item label="角色名称" validateStatus={errors.name ? 'error' : undefined} help={errors.name}>
                        <Input value={data.name} onChange={(event) => setData('name', event.target.value)} />
                    </Form.Item>
                    <Form.Item label="角色标识" validateStatus={errors.code ? 'error' : undefined} help={errors.code}>
                        <Input value={data.code} onChange={(event) => setData('code', event.target.value)} />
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
                    <Form.Item label="审批流程" help="角色被申请时使用的审批流程，留空则使用默认流程">
                        <Select
                            allowClear
                            placeholder="使用默认流程"
                            value={data.approval_workflow_id ?? undefined}
                            onChange={(value) => setData('approval_workflow_id', value ?? null)}
                            options={workflows.map((workflow) => ({ value: workflow.id, label: workflow.name }))}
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
                        />
                    </Form.Item>
                    <Space>
                        <Button type="primary" htmlType="submit" loading={processing}>
                            保存
                        </Button>
                        <Link href="/admin/roles">
                            <Button>返回</Button>
                        </Link>
                    </Space>
                </Form>
            </Card>
        </AdminLayout>
    );
}
