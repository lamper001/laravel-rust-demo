import { Link } from '@inertiajs/react';
import { Button, Card, Descriptions, Space, Typography } from 'antd';

import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate } from '../../../lib/format';
import type { FailedJob } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    job: FailedJob;
}

export default function FailedJobsShow({ job }: Props) {
    const prettyPayload = (() => {
        try {
            return JSON.stringify(JSON.parse(job.payload), null, 2);
        } catch {
            return job.payload;
        }
    })();

    return (
        <AdminLayout title="失败任务详情">
            <Card style={{ maxWidth: 720 }}>
                <Descriptions
                    bordered
                    column={1}
                    items={[
                        { key: 'id', label: 'ID', children: `#${job.id}` },
                        { key: 'job_id', label: '原任务 ID', children: job.job_id },
                        { key: 'connection', label: '连接', children: job.connection },
                        { key: 'queue', label: '队列', children: job.queue },
                        { key: 'failed_at', label: '失败时间', children: formatDate(job.failed_at) },
                    ]}
                />
                <Typography.Paragraph strong style={{ marginTop: 16, marginBottom: 8 }}>
                    错误信息
                </Typography.Paragraph>
                <pre
                    style={{
                        background: '#fff1f0',
                        padding: 12,
                        borderRadius: 6,
                        overflow: 'auto',
                        maxHeight: 300,
                        margin: 0,
                    }}
                >
                    {job.error}
                </pre>
                <Typography.Paragraph strong style={{ marginTop: 16, marginBottom: 8 }}>
                    负载 (payload)
                </Typography.Paragraph>
                <pre
                    style={{
                        background: '#fafafa',
                        padding: 12,
                        borderRadius: 6,
                        overflow: 'auto',
                        maxHeight: 300,
                        margin: 0,
                    }}
                >
                    {prettyPayload}
                </pre>
                <Space style={{ marginTop: 16 }}>
                    <Link href="/admin/jobs/failed">
                        <Button>返回</Button>
                    </Link>
                </Space>
            </Card>
        </AdminLayout>
    );
}
