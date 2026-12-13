import { Link, usePage } from '@inertiajs/react';
import { Button, Card, Col, Layout, Row, Space, Typography } from 'antd';

import type { AuthPageProps } from '../types';

interface Props {
    laravelVersion: string;
}

const features = [
    {
        title: 'RBAC 权限管理',
        description: '用户、角色、权限三位一体，细粒度控制每个操作。',
    },
    {
        title: '动态菜单',
        description: '侧边栏菜单由权限码驱动，按角色自动过滤。',
    },
    {
        title: '审计与登录日志',
        description: '关键操作全程留痕，登录行为可追溯。',
    },
];

export default function Welcome({ laravelVersion }: Props) {
    const { auth, name } = usePage<AuthPageProps>().props;
    const user = auth?.user ?? null;

    return (
        <Layout style={{ minHeight: '100vh' }}>
            <Layout.Header
                style={{
                    background: '#fff',
                    borderBottom: '1px solid #f0f0f0',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'space-between',
                }}
            >
                <Typography.Text strong style={{ fontSize: 16 }}>
                    {name ?? 'Laravel for Rust'}
                </Typography.Text>
                <Space size="middle">
                    {user ? (
                        <>
                            <Link href="/dashboard">后台</Link>
                            <Link href="/logout" method="post" as="button">
                                退出
                            </Link>
                        </>
                    ) : (
                        <>
                            <Link href="/login">登录</Link>
                            <Link href="/register">
                                <Button type="primary">注册</Button>
                            </Link>
                        </>
                    )}
                </Space>
            </Layout.Header>

            <Layout.Content
                style={{
                    display: 'flex',
                    flexDirection: 'column',
                    alignItems: 'center',
                    justifyContent: 'center',
                    textAlign: 'center',
                    padding: '48px 24px',
                }}
            >
                <Typography.Title style={{ marginBottom: 8 }}>Laravel for Rust</Typography.Title>
                <Typography.Paragraph type="secondary" style={{ maxWidth: 560, fontSize: 16 }}>
                    一个企业级后台管理系统，内置 RBAC 权限、动态菜单、用户与角色管理。
                </Typography.Paragraph>

                <Space size="middle" style={{ margin: '24px 0 48px' }}>
                    {user ? (
                        <Link href="/dashboard">
                            <Button type="primary" size="large">
                                进入后台
                            </Button>
                        </Link>
                    ) : (
                        <Link href="/login">
                            <Button type="primary" size="large">
                                立即登录
                            </Button>
                        </Link>
                    )}
                    <a href="https://laravel.com/rust/docs" target="_blank" rel="noreferrer">
                        <Button size="large">查看文档</Button>
                    </a>
                </Space>

                <Row gutter={[16, 16]} justify="center" style={{ maxWidth: 960, width: '100%' }}>
                    {features.map((feature) => (
                        <Col key={feature.title} xs={24} sm={12} lg={8}>
                            <Card title={feature.title} style={{ height: '100%' }}>
                                <Typography.Text type="secondary">{feature.description}</Typography.Text>
                            </Card>
                        </Col>
                    ))}
                </Row>
            </Layout.Content>

            <Layout.Footer style={{ textAlign: 'center' }}>Laravel for Rust v{laravelVersion}</Layout.Footer>
        </Layout>
    );
}
