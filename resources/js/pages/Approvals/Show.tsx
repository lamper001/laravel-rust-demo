import { CheckOutlined } from '@ant-design/icons';
import { router, usePage } from '@inertiajs/react';
import { Button, Card, Descriptions, Flex, Input, Popconfirm, Space, Steps, Tag, Typography } from 'antd';
import { useState } from 'react';

import UserSelectModal from '../../components/UserSelectModal';
import AdminLayout from '../../layouts/AdminLayout';
import { APPROVAL_STATUS, RECORD_ACTION_LABELS, durationLabel } from '../../lib/approval';
import { formatDate } from '../../lib/format';
import type { AuthPageProps } from '../../types';
import type { Role } from '../../types/admin';
import type {
    NodeProgressView,
    NodeStatus,
    RecordView,
    RoleApplication,
    UserOption,
    WorkflowInstance,
    WorkflowTask,
} from '../../types/approval';

interface Props extends AuthPageProps {
    application: RoleApplication;
    instance: WorkflowInstance | null;
    nodes: NodeProgressView[];
    submit_record: RecordView | null;
    roles: Role[];
    my_task: WorkflowTask | null;
    users: UserOption[];
}

export default function ApprovalsShow({ application, instance, nodes, submit_record, roles, my_task, users }: Props) {
    const user = usePage<AuthPageProps>().props.auth?.user ?? null;
    const [comment, setComment] = useState('');
    const [modal, setModal] = useState<null | { mode: 'transfer' | 'add' }>(null);

    const status = APPROVAL_STATUS[application.status];
    const roleNames = roles.map((role) => role.name).join('、');
    const isApplicant = user?.id === application.applicant_id;
    const canWithdraw = isApplicant && application.status === 'pending';
    const currentStep = nodes.findIndex((node) => node.status === 'current');

    function decide(action: 'approve' | 'reject') {
        if (!my_task) return;
        router.post(`/approval-tasks/${my_task.id}/${action}`, { comment });
    }

    return (
        <AdminLayout title="申请详情">
            <Card title={`${instance?.title ?? '权限申请'} · #${application.id}`}>
                <Descriptions column={2} bordered size="small">
                    <Descriptions.Item label="申请角色">{roleNames || '—'}</Descriptions.Item>
                    <Descriptions.Item label="有效期">{durationLabel(application.duration)}</Descriptions.Item>
                    <Descriptions.Item label="到期时间">{formatDate(application.expires_at)}</Descriptions.Item>
                    <Descriptions.Item label="状态">
                        <Tag color={status.color}>{status.label}</Tag>
                    </Descriptions.Item>
                    <Descriptions.Item label="申请理由" span={2}>
                        {application.reason}
                    </Descriptions.Item>
                </Descriptions>
            </Card>

            <Card title="审批进度" style={{ marginTop: 16 }}>
                {submit_record && (
                    <div style={{ marginBottom: 16 }}>
                        <Typography.Text strong>{submit_record.operator_name}</Typography.Text>
                        <Typography.Text> 提交申请</Typography.Text>
                        <Typography.Text type="secondary"> · {formatDate(submit_record.created_at)}</Typography.Text>
                    </div>
                )}

                {nodes.length === 0 ? (
                    <Typography.Text type="secondary">暂无审批节点</Typography.Text>
                ) : (
                    <Steps
                        orientation="vertical"
                        current={currentStep}
                        items={nodes.map((node) => ({
                            status: nodeStatusToStep(node.status),
                            title: node.name,
                            icon: node.status === 'current' ? <CheckOutlined /> : undefined,
                            styles: {
                                icon:
                                    node.status === 'done'
                                        ? { backgroundColor: '#52c41a', color: '#fff' }
                                        : node.status === 'current'
                                          ? { backgroundColor: '#1677ff', color: '#fff', fontSize: 14 }
                                          : undefined,
                            },
                            content: (
                                <div>
                                    {node.assignees.length > 0 && (
                                        <div style={{ marginBottom: 4 }}>
                                            <Typography.Text type="secondary">
                                                审批人：{node.assignees.join('、')}
                                            </Typography.Text>
                                        </div>
                                    )}
                                    {node.records.map((record) => (
                                        <div key={record.id}>
                                            <Typography.Text>{record.operator_name}</Typography.Text>
                                            <Typography.Text> {recordLabel(record)}</Typography.Text>
                                            <Typography.Text type="secondary">
                                                {' '}
                                                · {formatDate(record.created_at)}
                                            </Typography.Text>
                                        </div>
                                    ))}
                                </div>
                            ),
                        }))}
                    />
                )}
            </Card>

            {my_task || canWithdraw ? (
                <Card style={{ marginTop: 16 }}>
                    {my_task ? (
                        <Flex vertical gap={12} style={{ width: '100%' }}>
                            <Input.TextArea
                                rows={2}
                                value={comment}
                                onChange={(event) => setComment(event.target.value)}
                                placeholder="审批意见（可选）"
                            />
                            <Space>
                                <Button type="primary" onClick={() => decide('approve')}>
                                    同意
                                </Button>
                                <Popconfirm
                                    title="确认驳回该申请?"
                                    onConfirm={() => decide('reject')}
                                    okText="驳回"
                                    okButtonProps={{ danger: true }}
                                >
                                    <Button danger>驳回</Button>
                                </Popconfirm>
                                <Button onClick={() => setModal({ mode: 'transfer' })}>转交</Button>
                                <Button onClick={() => setModal({ mode: 'add' })}>加签</Button>
                            </Space>
                        </Flex>
                    ) : (
                        <Popconfirm
                            title="确认撤回该申请?"
                            onConfirm={() => router.post(`/approvals/${application.id}/withdraw`)}
                            okText="撤回"
                        >
                            <Button>撤回申请</Button>
                        </Popconfirm>
                    )}
                </Card>
            ) : null}

            <UserSelectModal
                open={modal !== null && my_task !== null}
                mode={modal?.mode ?? 'transfer'}
                taskId={my_task?.id ?? 0}
                users={users}
                onClose={() => setModal(null)}
            />
        </AdminLayout>
    );
}

function nodeStatusToStep(status: NodeStatus): 'finish' | 'process' | 'wait' | 'error' {
    switch (status) {
        case 'done':
            return 'finish';
        case 'current':
            return 'process';
        case 'rejected':
            return 'error';
        default:
            return 'wait';
    }
}

function recordLabel(record: RecordView): string {
    if (record.action === 'transfer' || record.action === 'add') {
        return record.comment ?? RECORD_ACTION_LABELS[record.action] ?? record.action;
    }
    return RECORD_ACTION_LABELS[record.action] ?? record.action;
}
