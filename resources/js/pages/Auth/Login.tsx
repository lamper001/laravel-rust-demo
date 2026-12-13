import { Link, useForm } from '@inertiajs/react';
import { Alert, Button, Checkbox, Form, Input, Typography } from 'antd';

import AuthLayout from '../../layouts/AuthLayout';
import type { AuthPageProps } from '../../types';

type Props = AuthPageProps;

interface LoginForm {
    login: string;
    password: string;
    remember: boolean;
}

export default function Login({ status }: Props) {
    const { data, setData, post, processing, errors } = useForm<LoginForm>({
        login: '',
        password: '',
        remember: false,
    });

    function submit() {
        post('/login', {
            onError: () => setData('password', ''),
        });
    }

    return (
        <AuthLayout title="欢迎回来" description="使用邮箱或用户名和密码登录你的账户。">
            {status && <Alert type="info" showIcon title={status} style={{ marginBottom: 16 }} />}

            <Form layout="vertical" onFinish={submit}>
                <Form.Item label="邮箱或用户名" validateStatus={errors.login ? 'error' : undefined} help={errors.login}>
                    <Input
                        autoComplete="username"
                        autoFocus
                        value={data.login}
                        onChange={(event) => setData('login', event.target.value)}
                    />
                </Form.Item>
                <Form.Item label="密码" validateStatus={errors.password ? 'error' : undefined} help={errors.password}>
                    <Input.Password
                        autoComplete="current-password"
                        value={data.password}
                        onChange={(event) => setData('password', event.target.value)}
                    />
                </Form.Item>
                <Form.Item>
                    <Checkbox checked={data.remember} onChange={(event) => setData('remember', event.target.checked)}>
                        记住我
                    </Checkbox>
                </Form.Item>
                <Button type="primary" htmlType="submit" loading={processing} block>
                    登录
                </Button>
            </Form>

            <div style={{ marginTop: 16, textAlign: 'center' }}>
                <Typography.Text type="secondary">还没有账户? </Typography.Text>
                <Link href="/register">立即注册</Link>
            </div>
        </AuthLayout>
    );
}
