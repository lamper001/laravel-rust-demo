import { router, usePage } from '@inertiajs/react';
import { Button, Popconfirm, Table, Typography } from 'antd';

import AdminLayout from '../../../layouts/AdminLayout';
import { can } from '../../../lib/permissions';
import type { ScheduledTask } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    tasks: ScheduledTask[];
}

export default function ScheduledTasksIndex({ tasks }: Props) {
    const permissions = usePage<AuthPageProps>().props.auth?.permissions ?? [];

    return (
        <AdminLayout title="定时任务">
            <Typography.Paragraph type="secondary">
                以下任务由 schedule:run 按 Cron 表达式周期执行(UTC)。
            </Typography.Paragraph>

            <Table<ScheduledTask>
                rowKey="name"
                dataSource={tasks}
                pagination={false}
                locale={{ emptyText: '暂无定时任务' }}
                columns={[
                    { title: '任务', dataIndex: 'name' },
                    { title: '说明', dataIndex: 'description' },
                    { title: 'Cron 表达式', dataIndex: 'expression' },
                    {
                        title: '操作',
                        render: (_, task) =>
                            can(permissions, 'schedule.run') && (
                                <Popconfirm
                                    title="确认立即运行"
                                    description={`立即运行任务 ${task.name} 吗?`}
                                    okText="运行"
                                    onConfirm={() =>
                                        router.post(
                                            `/admin/scheduled-tasks/${task.name}/run`,
                                            {},
                                            { preserveScroll: true },
                                        )
                                    }
                                >
                                    <Button type="link" size="small" style={{ padding: 0 }}>
                                        立即运行
                                    </Button>
                                </Popconfirm>
                            ),
                    },
                ]}
            />
        </AdminLayout>
    );
}
