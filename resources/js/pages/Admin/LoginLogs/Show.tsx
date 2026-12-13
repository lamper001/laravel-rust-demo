import { Link } from '@inertiajs/react';
import { Button, Card, Descriptions, Space } from 'antd';

import StatusBadge from '../../../components/StatusBadge';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate } from '../../../lib/format';
import type { LoginLog, SelectOption } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    log: LoginLog;
    eventOptions: SelectOption[];
}

export default function LoginLogsShow({ log, eventOptions }: Props) {
    const eventLabel = eventOptions.find((option) => option.value === log.event)?.label ?? log.event;

    return (
        <AdminLayout title="登录日志详情">
            <Card style={{ maxWidth: 980 }}>
                <Descriptions
                    bordered
                    column={1}
                    items={[
                        { key: 'email', label: '邮箱', children: log.email },
                        { key: 'event', label: '事件', children: eventLabel },
                        { key: 'user_id', label: '用户 ID', children: log.user_id ?? '—' },
                        { key: 'created_at', label: '时间', children: formatDate(log.created_at) },
                        { key: 'ip', label: 'IP', children: log.ip_address ?? '—' },
                        {
                            key: 'ua',
                            label: 'User-Agent',
                            styles: { label: { width: 140 } },
                            children: log.user_agent ?? '—',
                        },
                    ]}
                />
                <div style={{ marginTop: 16 }}>
                    <StatusBadge active={log.successful} activeLabel="成功" inactiveLabel="失败" />
                </div>
                <Space style={{ marginTop: 16 }}>
                    <Link href="/admin/login-logs">
                        <Button>返回</Button>
                    </Link>
                </Space>
            </Card>
        </AdminLayout>
    );
}
