import { Link, usePage } from '@inertiajs/react';
import { Card, Col, Row, Statistic, Table, Tag } from 'antd';
import type { TableColumnsType } from 'antd';

import AdminLayout from '../layouts/AdminLayout';
import { APPROVAL_STATUS } from '../lib/approval';
import { can } from '../lib/permissions';
import { formatDate } from '../lib/format';
import type { AuditLog, AdminStats, LoginLog } from '../types/admin';
import type { DashboardTask, RoleApplication } from '../types/approval';
import type { AuthPageProps } from '../types';

interface Props extends AuthPageProps {
    stats: AdminStats;
    recentAuditLogs: AuditLog[];
    recentLoginLogs: LoginLog[];
    myApplications: RoleApplication[];
    myPendingTasks: DashboardTask[];
}

export default function Dashboard({ stats, recentAuditLogs, recentLoginLogs, myApplications, myPendingTasks }: Props) {
    const auth = usePage<AuthPageProps>().props.auth;
    const permissions = auth?.permissions ?? [];
    const isSuperAdmin = auth?.user?.isSuperAdmin ?? false;

    const cards = [
        { label: '用户', value: stats.users, href: '/admin/users', code: 'users.view' },
        { label: '角色', value: stats.roles, href: '/admin/roles', code: 'roles.view' },
        { label: '权限', value: stats.permissions, href: '/admin/permissions', code: 'permissions.view' },
        { label: '菜单', value: stats.menus, href: '/admin/menus', code: 'menus.view' },
    ];

    const applicationColumns: TableColumnsType<RoleApplication> = [
        {
            title: '申请',
            render: (_, application) => (
                <Link href={`/approvals/${application.id}`}>申请 {application.role_ids.length} 个角色</Link>
            ),
        },
        {
            title: '状态',
            render: (_, application) => {
                const status = APPROVAL_STATUS[application.status];
                return <Tag color={status.color}>{status.label}</Tag>;
            },
        },
        { title: '时间', dataIndex: 'created_at', render: (value: string) => formatDate(value) },
    ];

    const taskColumns: TableColumnsType<DashboardTask> = [
        {
            title: '申请',
            render: (_, task) => <Link href={`/approvals/${task.application_id}`}>{task.title}</Link>,
        },
        { title: '时间', dataIndex: 'created_at', render: (value: string) => formatDate(value) },
    ];

    const auditColumns: TableColumnsType<AuditLog> = [
        ...(isSuperAdmin
            ? [{ title: '用户名', dataIndex: 'user_name', render: (value: string | null) => value ?? '—' }]
            : []),
        { title: '操作', dataIndex: 'action' },
        { title: '摘要', dataIndex: 'description', ellipsis: true },
        { title: '时间', dataIndex: 'created_at', render: (value: string) => formatDate(value) },
    ];

    const loginColumns: TableColumnsType<LoginLog> = [
        ...(isSuperAdmin
            ? [{ title: '用户名', dataIndex: 'user_name', render: (value: string | null) => value ?? '—' }]
            : []),
        { title: '邮箱', dataIndex: 'email' },
        { title: '事件', dataIndex: 'event' },
        { title: '时间', dataIndex: 'created_at', render: (value: string) => formatDate(value) },
    ];

    return (
        <AdminLayout title="后台首页">
            <Row gutter={[16, 16]}>
                {cards.map((card) => (
                    <Col key={card.label} xs={12} lg={6}>
                        <Card>
                            <Statistic title={card.label} value={card.value} />
                            {can(permissions, card.code) && (
                                <div style={{ marginTop: 8 }}>
                                    <Link href={card.href}>管理 {card.label} →</Link>
                                </div>
                            )}
                        </Card>
                    </Col>
                ))}
            </Row>

            <Row gutter={[16, 16]} style={{ marginTop: 16 }}>
                <Col xs={24} lg={12}>
                    <Card title="我的申请" extra={<Link href="/approvals">查看全部</Link>}>
                        <Table<RoleApplication>
                            rowKey="id"
                            size="small"
                            pagination={false}
                            dataSource={myApplications}
                            columns={applicationColumns}
                        />
                    </Card>
                </Col>
                <Col xs={24} lg={12}>
                    <Card title="待我审批" extra={<Link href="/approval-tasks">查看全部</Link>}>
                        <Table<DashboardTask>
                            rowKey="id"
                            size="small"
                            pagination={false}
                            dataSource={myPendingTasks}
                            columns={taskColumns}
                        />
                    </Card>
                </Col>
            </Row>

            <Row gutter={[16, 16]} style={{ marginTop: 16 }}>
                <Col xs={24} lg={12}>
                    <Card title="最近操作日志" extra={<Link href="/admin/audit-logs">查看全部</Link>}>
                        <Table<AuditLog>
                            rowKey="id"
                            size="small"
                            pagination={false}
                            dataSource={recentAuditLogs}
                            columns={auditColumns}
                        />
                    </Card>
                </Col>
                <Col xs={24} lg={12}>
                    <Card title="最近登录日志" extra={<Link href="/admin/login-logs">查看全部</Link>}>
                        <Table<LoginLog>
                            rowKey="id"
                            size="small"
                            pagination={false}
                            dataSource={recentLoginLogs}
                            columns={loginColumns}
                        />
                    </Card>
                </Col>
            </Row>
        </AdminLayout>
    );
}
