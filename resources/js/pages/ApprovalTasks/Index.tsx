import { Link, router, usePage } from '@inertiajs/react';
import { Empty, Space, Table, Tabs, Tag, Typography } from 'antd';
import { useState } from 'react';

import UserSelectModal from '../../components/UserSelectModal';
import AdminLayout from '../../layouts/AdminLayout';
import { TASK_STATUS } from '../../lib/approval';
import { formatDate } from '../../lib/format';
import type { AuthPageProps } from '../../types';
import type { ApprovalTaskView, UserOption } from '../../types/approval';

interface Props extends AuthPageProps {
    pending: ApprovalTaskView[];
    acted: ApprovalTaskView[];
    users: UserOption[];
}

export default function ApprovalTasksIndex({ pending, acted, users }: Props) {
    const [modal, setModal] = useState<{ mode: 'transfer' | 'add'; task: ApprovalTaskView } | null>(null);
    const { url } = usePage<AuthPageProps>();
    const activeKey = url.split('?')[0] === '/approval-tasks/finished' ? 'finished' : 'pending';

    function onTabChange(key: string) {
        router.visit(key === 'finished' ? '/approval-tasks/finished' : '/approval-tasks', {
            preserveScroll: true,
        });
    }

    return (
        <AdminLayout title="审批中心">
            <Tabs
                activeKey={activeKey}
                onChange={onTabChange}
                items={[
                    {
                        key: 'pending',
                        label: `待我审批 (${pending.length})`,
                        children: (
                            <Table<ApprovalTaskView>
                                rowKey="id"
                                dataSource={pending}
                                pagination={false}
                                columns={[
                                    { title: '申请', dataIndex: 'title' },
                                    {
                                        title: '提交时间',
                                        dataIndex: 'created_at',
                                        render: (value) => formatDate(value),
                                    },
                                    {
                                        title: '操作',
                                        render: (_, task) => (
                                            <Space size="middle">
                                                <Link href={`/approvals/${task.application_id}`}>去审批</Link>
                                                <Typography.Link onClick={() => setModal({ mode: 'transfer', task })}>
                                                    转交
                                                </Typography.Link>
                                                <Typography.Link onClick={() => setModal({ mode: 'add', task })}>
                                                    加签
                                                </Typography.Link>
                                            </Space>
                                        ),
                                    },
                                ]}
                                locale={{ emptyText: <Empty description="暂无待办" /> }}
                            />
                        ),
                    },
                    {
                        key: 'finished',
                        label: `我已审批 (${acted.length})`,
                        children: (
                            <Table<ApprovalTaskView>
                                rowKey="id"
                                dataSource={acted}
                                pagination={false}
                                columns={[
                                    { title: '申请', dataIndex: 'title' },
                                    {
                                        title: '结果',
                                        render: (_, task) => {
                                            const status = TASK_STATUS[task.status];
                                            return <Tag color={status.color}>{status.label}</Tag>;
                                        },
                                    },
                                    { title: '意见', dataIndex: 'comment', render: (value) => value ?? '—' },
                                    {
                                        title: '处理时间',
                                        dataIndex: 'acted_at',
                                        render: (value) => formatDate(value),
                                    },
                                    {
                                        title: '操作',
                                        render: (_, task) => (
                                            <Link href={`/approvals/${task.application_id}`}>详情</Link>
                                        ),
                                    },
                                ]}
                                locale={{ emptyText: <Empty description="暂无记录" /> }}
                            />
                        ),
                    },
                ]}
            />

            <UserSelectModal
                open={modal !== null}
                mode={modal?.mode ?? 'transfer'}
                taskId={modal?.task.id ?? 0}
                users={users}
                onClose={() => setModal(null)}
            />
        </AdminLayout>
    );
}
