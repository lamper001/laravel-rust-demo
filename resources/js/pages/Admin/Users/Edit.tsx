import { Link, router, useForm, usePage } from '@inertiajs/react';
import { Button, Card, Checkbox, Form, Input, Popconfirm, Space, Switch } from 'antd';
import { useState } from 'react';

import FormModal from '../../../components/FormModal';
import AdminLayout from '../../../layouts/AdminLayout';
import { can } from '../../../lib/permissions';
import type { AdminUser, Role } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    user: AdminUser;
    roles: Role[];
}

interface EditUserForm {
    name: string;
    email: string;
    username: string;
    is_active: boolean;
    role_ids: number[];
}

interface PasswordForm {
    password: string;
    password_confirmation: string;
}

export default function UsersEdit({ user, roles }: Props) {
    const permissions = usePage<AuthPageProps>().props.auth?.permissions ?? [];
    const [passwordOpen, setPasswordOpen] = useState(false);

    const { data, setData, put, processing, errors } = useForm<EditUserForm>({
        name: user.name,
        email: user.email,
        username: user.username ?? '',
        is_active: user.is_active,
        role_ids: user.roles?.map((role) => role.id) ?? [],
    });

    const passwordForm = useForm<PasswordForm>({ password: '', password_confirmation: '' });

    function submit() {
        put(`/admin/users/${user.id}`);
    }

    function submitPassword() {
        passwordForm.put(`/admin/users/${user.id}/password`, {
            preserveScroll: true,
            onSuccess: () => {
                setPasswordOpen(false);
                passwordForm.reset('password', 'password_confirmation');
            },
        });
    }

    return (
        <AdminLayout title="编辑用户">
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
                    <Form.Item label="状态">
                        <Switch
                            checked={data.is_active}
                            onChange={(value) => setData('is_active', value)}
                            checkedChildren="启用"
                            unCheckedChildren="禁用"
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
                    <Space wrap>
                        <Button type="primary" htmlType="submit" loading={processing}>
                            保存
                        </Button>
                        <Link href="/admin/users">
                            <Button>返回</Button>
                        </Link>
                        {can(permissions, 'users.reset_password') && (
                            <Button onClick={() => setPasswordOpen(true)}>重置密码</Button>
                        )}
                        {can(permissions, 'users.delete') && !user.is_super_admin && (
                            <Popconfirm
                                title="确认删除用户"
                                description={`确定删除 ${user.email} 吗?`}
                                okText="删除"
                                okButtonProps={{ danger: true }}
                                onConfirm={() => router.delete(`/admin/users/${user.id}`, { preserveScroll: true })}
                            >
                                <Button danger>删除用户</Button>
                            </Popconfirm>
                        )}
                    </Space>
                </Form>
            </Card>

            <FormModal open={passwordOpen} title="重置密码" onClose={() => setPasswordOpen(false)}>
                <Form layout="vertical" onFinish={submitPassword}>
                    <Form.Item
                        label="新密码"
                        validateStatus={passwordForm.errors.password ? 'error' : undefined}
                        help={passwordForm.errors.password}
                    >
                        <Input.Password
                            autoComplete="new-password"
                            value={passwordForm.data.password}
                            onChange={(event) => passwordForm.setData('password', event.target.value)}
                        />
                    </Form.Item>
                    <Form.Item
                        label="确认新密码"
                        validateStatus={passwordForm.errors.password_confirmation ? 'error' : undefined}
                        help={passwordForm.errors.password_confirmation}
                    >
                        <Input.Password
                            autoComplete="new-password"
                            value={passwordForm.data.password_confirmation}
                            onChange={(event) => passwordForm.setData('password_confirmation', event.target.value)}
                        />
                    </Form.Item>
                    <Button type="primary" htmlType="submit" loading={passwordForm.processing} block>
                        确认重置
                    </Button>
                </Form>
            </FormModal>
        </AdminLayout>
    );
}
