import { Link } from '@inertiajs/react';
import { Button, Card, Descriptions, Space, Typography } from 'antd';

import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate } from '../../../lib/format';
import type { Job } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    job: Job;
}

export default function JobsShow({ job }: Props) {
    const prettyPayload = (() => {
        try {
            return JSON.stringify(JSON.parse(job.payload), null, 2);
        } catch {
            return job.payload;
        }
    })();

    return (
        <AdminLayout title="任务详情">
            <Card style={{ maxWidth: 720 }}>
                <Descriptions
                    bordered
                    column={1}
                    items={[
                        { key: 'id', label: 'ID', children: `#${job.id}` },
                        { key: 'queue', label: '队列', children: job.queue },
                        { key: 'attempts', label: '尝试次数', children: job.attempts },
                        { key: 'status', label: '状态', children: job.reserved_at ? '处理中' : '待处理' },
                        { key: 'available_at', label: '可执行时间', children: formatDate(job.available_at) },
                        { key: 'reserved_at', label: '预留时间', children: formatDate(job.reserved_at) },
                        { key: 'created_at', label: '创建时间', children: formatDate(job.created_at) },
                    ]}
                />
                <Typography.Paragraph strong style={{ marginTop: 16, marginBottom: 8 }}>
                    负载 (payload)
                </Typography.Paragraph>
                <pre
                    style={{
                        background: '#fafafa',
                        padding: 12,
                        borderRadius: 6,
                        overflow: 'auto',
                        maxHeight: 400,
                        margin: 0,
                    }}
                >
                    {prettyPayload}
                </pre>
                <Space style={{ marginTop: 16 }}>
                    <Link href="/admin/jobs">
                        <Button>返回</Button>
                    </Link>
                </Space>
            </Card>
        </AdminLayout>
    );
}
