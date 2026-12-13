import { router, useForm } from '@inertiajs/react';
import { Button, Card, Form, Input, Modal, Popconfirm, Select, Space, Switch, Table, Typography } from 'antd';
import { useEffect, useState } from 'react';

import AdminLayout from '../../../layouts/AdminLayout';
import { userOptionLabel } from '../../../lib/approval';
import type { AuthPageProps } from '../../../types';
import type { Permission, Role } from '../../../types/admin';
import type { NodeApproverType, SignType, UserOption, WorkflowDefinition, WorkflowNode } from '../../../types/approval';

interface Props extends AuthPageProps {
    workflow: WorkflowDefinition;
    nodes: WorkflowNode[];
    users: UserOption[];
    permissions: Permission[];
    roles: Role[];
}

const APPROVER_TYPE_OPTIONS: { value: NodeApproverType; label: string }[] = [
    { value: 'super_admin', label: '超级管理员' },
    { value: 'permission', label: '指定权限码' },
    { value: 'role', label: '指定角色' },
    { value: 'user', label: '指定用户' },
];

const APPROVER_TYPE_LABELS: Record<NodeApproverType, string> = {
    super_admin: '超级管理员',
    permission: '指定权限码',
    role: '指定角色',
    user: '指定用户',
};

const SIGN_TYPE_LABELS: Record<SignType, string> = {
    any: '或签',
    all: '会签',
    sequential: '依次签',
};

const SIGN_TYPE_OPTIONS: { value: SignType; label: string }[] = [
    { value: 'any', label: '或签（任一审批人通过即可）' },
    { value: 'all', label: '会签（全部审批人通过）' },
    { value: 'sequential', label: '依次签（按顺序逐个审批）' },
];

interface NodeFormValues {
    name: string;
    approver_type: NodeApproverType;
    approver_value?: string | string[];
    sign_type: SignType;
}

export default function WorkflowsEdit({ workflow, nodes, users, permissions, roles }: Props) {
    return (
        <AdminLayout title={`编辑流程 · ${workflow.name}`}>
            <DefinitionCard workflow={workflow} />
            <NodesCard workflow={workflow} nodes={nodes} users={users} permissions={permissions} roles={roles} />
        </AdminLayout>
    );
}

function DefinitionCard({ workflow }: { workflow: WorkflowDefinition }) {
    const { data, setData, put, processing, errors } = useForm({
        name: workflow.name,
        code: workflow.code,
        description: workflow.description ?? '',
        is_active: workflow.is_active,
    });

    function submit() {
        put(`/admin/workflows/${workflow.id}`, { preserveScroll: true });
    }

    return (
        <Card title="流程信息">
            <Form layout="vertical" onFinish={submit}>
                <Form.Item label="流程名称" validateStatus={errors.name ? 'error' : undefined} help={errors.name}>
                    <Input value={data.name} onChange={(event) => setData('name', event.target.value)} />
                </Form.Item>

                <Form.Item label="流程标识" validateStatus={errors.code ? 'error' : undefined} help={errors.code}>
                    <Input value={data.code} onChange={(event) => setData('code', event.target.value)} />
                </Form.Item>

                <Form.Item
                    label="说明"
                    validateStatus={errors.description ? 'error' : undefined}
                    help={errors.description}
                >
                    <Input.TextArea
                        rows={2}
                        value={data.description}
                        onChange={(event) => setData('description', event.target.value)}
                    />
                </Form.Item>

                <Form.Item label="启用">
                    <Switch checked={data.is_active} onChange={(checked) => setData('is_active', checked)} />
                </Form.Item>

                <Button type="primary" htmlType="submit" loading={processing}>
                    保存
                </Button>
            </Form>
        </Card>
    );
}

function NodesCard({
    workflow,
    nodes,
    users,
    permissions,
    roles,
}: {
    workflow: WorkflowDefinition;
    nodes: WorkflowNode[];
    users: UserOption[];
    permissions: Permission[];
    roles: Role[];
}) {
    const [open, setOpen] = useState(false);
    const [editing, setEditing] = useState<WorkflowNode | null>(null);

    function openCreate() {
        setEditing(null);
        setOpen(true);
    }

    function openEdit(node: WorkflowNode) {
        setEditing(node);
        setOpen(true);
    }

    return (
        <Card
            title="审批节点"
            style={{ marginTop: 16 }}
            extra={
                <Button type="primary" onClick={openCreate}>
                    添加节点
                </Button>
            }
        >
            <Table<WorkflowNode>
                rowKey="id"
                dataSource={nodes}
                pagination={false}
                columns={[
                    { title: '顺序', dataIndex: 'sort_order', width: 80 },
                    { title: '名称', dataIndex: 'name' },
                    { title: '审批人类型', render: (_, node) => APPROVER_TYPE_LABELS[node.approver_type] },
                    { title: '签署方式', render: (_, node) => SIGN_TYPE_LABELS[node.sign_type] },
                    { title: '规则值', render: (_, node) => displayApproverValue(node) },
                    {
                        title: '操作',
                        render: (_, node) => (
                            <Space size="middle">
                                <Typography.Link onClick={() => openEdit(node)}>编辑</Typography.Link>
                                <Popconfirm
                                    title="确认删除该节点?"
                                    onConfirm={() =>
                                        router.delete(`/admin/workflow-nodes/${node.id}`, { preserveScroll: true })
                                    }
                                    okText="删除"
                                    okButtonProps={{ danger: true }}
                                >
                                    <Typography.Link type="danger">删除</Typography.Link>
                                </Popconfirm>
                            </Space>
                        ),
                    },
                ]}
            />

            <NodeModal
                workflow={workflow}
                node={editing}
                users={users}
                permissions={permissions}
                roles={roles}
                open={open}
                onClose={() => setOpen(false)}
            />
        </Card>
    );
}

function NodeModal({
    workflow,
    node,
    users,
    permissions,
    roles,
    open,
    onClose,
}: {
    workflow: WorkflowDefinition;
    node: WorkflowNode | null;
    users: UserOption[];
    permissions: Permission[];
    roles: Role[];
    open: boolean;
    onClose: () => void;
}) {
    const [form] = Form.useForm<NodeFormValues>();
    const approverType = Form.useWatch('approver_type', form);

    useEffect(() => {
        if (!open) return;

        if (node) {
            form.setFieldsValue({
                name: node.name,
                approver_type: node.approver_type,
                approver_value: parseApproverValue(node),
                sign_type: node.sign_type,
            });
        } else {
            form.setFieldsValue({
                name: '',
                approver_type: 'super_admin',
                approver_value: undefined,
                sign_type: 'any',
            });
        }
    }, [open, node, form]);

    function submit() {
        form.validateFields()
            .then((values) => {
                const payload = {
                    name: values.name,
                    approver_type: values.approver_type,
                    approver_value: normalizeApproverValue(values.approver_type, values.approver_value),
                    sign_type: values.sign_type,
                };

                if (node) {
                    router.put(`/admin/workflow-nodes/${node.id}`, payload, {
                        preserveScroll: true,
                        onSuccess: onClose,
                    });
                } else {
                    router.post(`/admin/workflows/${workflow.id}/nodes`, payload, {
                        preserveScroll: true,
                        onSuccess: onClose,
                    });
                }
            })
            .catch(() => {});
    }

    return (
        <Modal
            open={open}
            destroyOnHidden
            title={node ? '编辑节点' : '添加节点'}
            onOk={submit}
            onCancel={onClose}
            okText="保存"
        >
            <Form
                form={form}
                layout="vertical"
                onValuesChange={(changed) => {
                    if ('approver_type' in changed) {
                        form.setFieldValue('approver_value', undefined);
                    }
                }}
            >
                <Form.Item name="name" label="节点名称" rules={[{ required: true, message: '请输入节点名称' }]}>
                    <Input placeholder="如 一级审批" />
                </Form.Item>

                <Form.Item name="approver_type" label="审批人类型" rules={[{ required: true }]}>
                    <Select options={APPROVER_TYPE_OPTIONS} />
                </Form.Item>

                <Form.Item name="sign_type" label="签署方式" rules={[{ required: true }]}>
                    <Select options={SIGN_TYPE_OPTIONS} />
                </Form.Item>

                {approverType === 'user' ? (
                    <Form.Item
                        name="approver_value"
                        label="审批人（用户名）"
                        rules={[{ required: true, message: '请选择审批人' }]}
                    >
                        <Select
                            mode="multiple"
                            showSearch={{ optionFilterProp: 'label' }}
                            placeholder="选择审批人用户名"
                            options={users.map((user) => ({
                                value: user.username ?? user.name,
                                label: userOptionLabel(user),
                            }))}
                        />
                    </Form.Item>
                ) : approverType === 'permission' ? (
                    <Form.Item
                        name="approver_value"
                        label="权限码"
                        rules={[{ required: true, message: '请选择权限码' }]}
                    >
                        <Select
                            showSearch={{ optionFilterProp: 'label' }}
                            placeholder="选择权限码"
                            options={permissions.map((permission) => ({
                                value: permission.code,
                                label: `${permission.code}（${permission.name}）`,
                            }))}
                        />
                    </Form.Item>
                ) : approverType === 'role' ? (
                    <Form.Item name="approver_value" label="角色" rules={[{ required: true, message: '请选择角色' }]}>
                        <Select
                            showSearch={{ optionFilterProp: 'label' }}
                            placeholder="选择角色"
                            options={roles.map((role) => ({
                                value: role.code,
                                label: `${role.code}（${role.name}）`,
                            }))}
                        />
                    </Form.Item>
                ) : null}
            </Form>
        </Modal>
    );
}

function displayApproverValue(node: WorkflowNode): string {
    if (node.approver_type === 'user' && node.approver_value) {
        try {
            const parsed = JSON.parse(node.approver_value);
            if (Array.isArray(parsed)) return parsed.join('、');
        } catch {
            // fall through
        }
    }
    return node.approver_value ?? '—';
}

function parseApproverValue(node: WorkflowNode): string | string[] {
    if (node.approver_type === 'user' && node.approver_value) {
        try {
            const parsed = JSON.parse(node.approver_value);
            return Array.isArray(parsed) ? parsed : [node.approver_value];
        } catch {
            return [node.approver_value];
        }
    }
    return node.approver_value ?? '';
}

function normalizeApproverValue(type: NodeApproverType, value?: string | string[]): string {
    if (type === 'super_admin') return '';
    if (type === 'user') {
        const usernames = Array.isArray(value) ? value.filter((username) => username) : [];
        return JSON.stringify(usernames);
    }
    return (value as string) ?? '';
}
