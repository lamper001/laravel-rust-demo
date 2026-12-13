import { Link, usePage } from '@inertiajs/react';
import { Card, Layout, Space, Typography } from 'antd';
import type { ReactNode } from 'react';

import type { AuthPageProps } from '../types';

interface Props {
    title: string;
    description: string;
    children: ReactNode;
}

export default function AuthLayout({ title, description, children }: Props) {
    const { name, auth } = usePage<AuthPageProps>().props;
    const user = auth?.user ?? null;

    return (
        <Layout style={{ minHeight: '100vh' }}>
            <Layout.Header
                style={{
                    background: '#fff',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'space-between',
                    padding: '0 24px',
                    borderBottom: '1px solid #f0f0f0',
                }}
            >
                <Link href="/" style={{ fontWeight: 600, fontSize: 16 }}>
                    {name ?? '应用'}
                </Link>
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
                            <Link href="/register">注册</Link>
                        </>
                    )}
                </Space>
            </Layout.Header>

            <Layout.Content
                style={{
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    padding: 24,
                    background: '#f5f5f5',
                }}
            >
                <Card style={{ width: '100%', maxWidth: 420 }}>
                    <Typography.Title level={2} style={{ marginTop: 0 }}>
                        {title}
                    </Typography.Title>
                    <Typography.Paragraph type="secondary">{description}</Typography.Paragraph>
                    {children}
                </Card>
            </Layout.Content>
        </Layout>
    );
}
