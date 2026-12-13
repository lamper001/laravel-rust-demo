import { Link, useForm } from '@inertiajs/react';
import { Alert, Button, Form, Input, Typography } from 'antd';

import AuthLayout from '../../layouts/AuthLayout';
import type { AuthPageProps } from '../../types';

type Props = AuthPageProps;

interface RegistrationForm {
    name: string;
    email: string;
    username: string;
    password: string;
    password_confirmation: string;
}

export default function Register({ status }: Props) {
    const { data, setData, post, processing, errors } = useForm<RegistrationForm>({
        name: '',
        email: '',
        username: '',
        password: '',
        password_confirmation: '',
    });

    function submit() {
        post('/register', {
            onError: () => {
                setData('password', '');
                setData('password_confirmation', '');
            },
        });
    }

    return (
        <AuthLayout title="创建账户" description="填写以下信息,即可开始使用。">
            {status && <Alert type="info" showIcon title={status} style={{ marginBottom: 16 }} />}

            <Form layout="vertical" onFinish={submit}>
                <Form.Item label="姓名" validateStatus={errors.name ? 'error' : undefined} help={errors.name}>
                    <Input
                        autoComplete="name"
                        value={data.name}
                        onChange={(event) => setData('name', event.target.value)}
                    />
                </Form.Item>
                <Form.Item label="邮箱地址" validateStatus={errors.email ? 'error' : undefined} help={errors.email}>
                    <Input
                        type="email"
                        autoComplete="email"
                        value={data.email}
                        onChange={(event) => setData('email', event.target.value)}
                    />
                </Form.Item>
                <Form.Item label="用户名" validateStatus={errors.username ? 'error' : undefined} help={errors.username}>
                    <Input
                        autoComplete="username"
                        value={data.username}
                        onChange={(event) => setData('username', event.target.value)}
                        placeholder="用于登录"
                    />
                </Form.Item>
                <Form.Item label="密码" validateStatus={errors.password ? 'error' : undefined} help={errors.password}>
                    <Input.Password
                        autoComplete="new-password"
                        value={data.password}
                        onChange={(event) => setData('password', event.target.value)}
                    />
                </Form.Item>
                <Form.Item
                    label="确认密码"
                    validateStatus={errors.password_confirmation ? 'error' : undefined}
                    help={errors.password_confirmation}
                >
                    <Input.Password
                        autoComplete="new-password"
                        value={data.password_confirmation}
                        onChange={(event) => setData('password_confirmation', event.target.value)}
                    />
                </Form.Item>
                <Button type="primary" htmlType="submit" loading={processing} block>
                    注册
                </Button>
            </Form>

            <div style={{ marginTop: 16, textAlign: 'center' }}>
                <Typography.Text type="secondary">已有账户? </Typography.Text>
                <Link href="/login">前往登录</Link>
            </div>
        </AuthLayout>
    );
}
