import { Link } from '@inertiajs/react';
import { Button, Card, Descriptions, Space, Typography } from 'antd';

import AdminLayout from '../../../layouts/AdminLayout';
import { actionLabel } from '../../../lib/audit';
import { formatDate } from '../../../lib/format';
import type { AuditLog } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    log: AuditLog;
}

export default function AuditLogsShow({ log }: Props) {
    return (
        <AdminLayout title="操作日志详情">
            <Card style={{ maxWidth: 980 }}>
                <Descriptions
                    bordered
                    column={1}
                    items={[
                        { key: 'action', label: '操作', children: actionLabel(log.action) },
                        { key: 'method', label: '请求方式', children: log.method ?? '—' },
                        { key: 'path', label: '接口地址', children: log.path ?? '—' },
                        { key: 'params', label: '请求参数', children: log.params ?? '—' },
                        { key: 'request_id', label: 'Request ID', children: log.request_id ?? '—' },
                        { key: 'created_at', label: '时间', children: formatDate(log.created_at) },
                        { key: 'user', label: '操作人', children: log.user_name ?? '—' },
                        { key: 'user_id', label: '操作人 ID', children: log.user_id ?? '—' },
                        { key: 'target', label: '目标', children: `${log.target_type ?? '—'} ${log.target_id ?? ''}` },
                        { key: 'ip', label: 'IP', children: log.ip_address ?? '—' },
                        {
                            key: 'ua',
                            styles: { label: { width: 140 } },
                            label: 'User-Agent',
                            children: log.user_agent ?? '—',
                        },
                    ]}
                />
                <div style={{ marginTop: 16, background: '#fafafa', padding: 12, borderRadius: 6 }}>
                    <Typography.Paragraph style={{ margin: 0 }}>{log.description}</Typography.Paragraph>
                </div>
                <Space style={{ marginTop: 16 }}>
                    <Link href="/admin/audit-logs">
                        <Button>返回</Button>
                    </Link>
                </Space>
            </Card>
        </AdminLayout>
    );
}
