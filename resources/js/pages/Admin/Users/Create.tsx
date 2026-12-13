import { Link, useForm } from '@inertiajs/react';
import { Button, Card, Checkbox, Form, Input, Space } from 'antd';

import AdminLayout from '../../../layouts/AdminLayout';
import type { Role } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    roles: Role[];
}

interface CreateUserForm {
    name: string;
    email: string;
    username: string;
    password: string;
    password_confirmation: string;
    role_ids: number[];
}

export default function UsersCreate({ roles }: Props) {
    const { data, setData, post, processing, errors } = useForm<CreateUserForm>({
        name: '',
        email: '',
        username: '',
        password: '',
        password_confirmation: '',
        role_ids: [],
    });

    function submit() {
        post('/admin/users', {
            onError: () => {
                setData('password', '');
                setData('password_confirmation', '');
            },
        });
    }

    return (
        <AdminLayout title="新增用户">
            <Card style={{ maxWidth: 720 }}>
                <Form layout="vertical" onFinish={submit}>
                    <Form.Item label="姓名" validateStatus={errors.name ? 'error' : undefined} help={errors.name}>
                        <Input value={data.name} onChange={(event) => setData('name', event.target.value)} />
                    </Form.Item>
                    <Form.Item label="邮箱" validateStatus={errors.email ? 'error' : undefined} help={errors.email}>
                        <Input
                            type="email"
                            value={data.email}
                            onChange={(event) => setData('email', event.target.value)}
                        />
                    </Form.Item>
                    <Form.Item
                        label="用户名"
                        validateStatus={errors.username ? 'error' : undefined}
                        help={errors.username}
                    >
                        <Input
                            value={data.username}
                            onChange={(event) => setData('username', event.target.value)}
                            placeholder="用于登录"
                        />
                    </Form.Item>
                    <Form.Item
                        label="密码"
                        validateStatus={errors.password ? 'error' : undefined}
                        help={errors.password}
                    >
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
                    <Form.Item
                        label="角色"
                        validateStatus={errors.role_ids ? 'error' : undefined}
                        help={errors.role_ids}
                    >
                        <Checkbox.Group
                            options={roles.map((role) => ({ label: `${role.name} (${role.code})`, value: role.id }))}
                            value={data.role_ids}
                            onChange={(value) => setData('role_ids', value as number[])}
                        />
                    </Form.Item>
                    <Space>
                        <Button type="primary" htmlType="submit" loading={processing}>
                            保存
                        </Button>
                        <Link href="/admin/users">
                            <Button>返回</Button>
                        </Link>
                    </Space>
                </Form>
            </Card>
        </AdminLayout>
    );
}
