import { router, useForm } from '@inertiajs/react';
import { App, Avatar, Button, Card, Descriptions, Flex, Form, Input, Upload } from 'antd';
import { UploadOutlined, UserOutlined } from '@ant-design/icons';
import { useState } from 'react';

import AdminLayout from '../../layouts/AdminLayout';
import { formatDate } from '../../lib/format';
import type { AdminUser } from '../../types/admin';
import type { AuthPageProps } from '../../types';

interface Props extends AuthPageProps {
    user: AdminUser;
}

interface ProfileForm {
    name: string;
    email: string;
    username: string;
}

interface PasswordForm {
    current_password: string;
    password: string;
    password_confirmation: string;
}

export default function ProfileEdit({ user }: Props) {
    const { message } = App.useApp();
    const [avatarVersion, setAvatarVersion] = useState(0);
    const { data, setData, put, processing, errors } = useForm<ProfileForm>({
        name: user.name,
        email: user.email,
        username: user.username ?? '',
    });

    const passwordForm = useForm<PasswordForm>({
        current_password: '',
        password: '',
        password_confirmation: '',
    });

    function submitProfile() {
        put('/profile');
    }

    function handleAvatarSelected(file: File) {
        router.post(
            '/profile/avatar',
            { avatar: file },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setAvatarVersion((version) => version + 1);
                    window.dispatchEvent(new Event('avatar:updated'));
                },
                onError: (validationErrors) => {
                    const error = (validationErrors as Record<string, string>).avatar;
                    message.error(error ?? '头像上传失败，请重试。');
                },
            },
        );
    }

    function submitPassword() {
        passwordForm.put('/profile/password', {
            preserveScroll: true,
            onSuccess: () => passwordForm.reset(),
        });
    }

    return (
        <AdminLayout title="个人资料">
            <Flex vertical gap={16} style={{ width: '100%', maxWidth: 720 }}>
                <Card title="账号信息">
                    <Descriptions
                        column={1}
                        items={[
                            {
                                key: 'roles',
                                label: '角色',
                                children: user.roles?.map((role) => role.name).join('、') || '—',
                            },
                            { key: 'last_login', label: '最后登录', children: formatDate(user.last_login_at) },
                            { key: 'created_at', label: '创建时间', children: formatDate(user.created_at) },
                        ]}
                    />
                </Card>

                <Card title="修改个人资料">
                    <Form layout="vertical" onFinish={submitProfile}>
                        <Form.Item label="头像">
                            <Flex align="center" gap={16}>
                                <Avatar size={64} src={`/profile/avatar?v=${avatarVersion}`} icon={<UserOutlined />} />
                                <Upload
                                    accept="image/*"
                                    showUploadList={false}
                                    beforeUpload={(file) => {
                                        handleAvatarSelected(file);
                                        return false;
                                    }}
                                >
                                    <Button icon={<UploadOutlined />}>上传头像</Button>
                                </Upload>
                            </Flex>
                        </Form.Item>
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
                            />
                        </Form.Item>
                        <Button type="primary" htmlType="submit" loading={processing}>
                            保存资料
                        </Button>
                    </Form>
                </Card>

                <Card title="修改密码">
                    <Form layout="vertical" onFinish={submitPassword}>
                        <Form.Item
                            label="当前密码"
                            validateStatus={passwordForm.errors.current_password ? 'error' : undefined}
                            help={passwordForm.errors.current_password}
                        >
                            <Input.Password
                                autoComplete="current-password"
                                value={passwordForm.data.current_password}
                                onChange={(event) => passwordForm.setData('current_password', event.target.value)}
                            />
                        </Form.Item>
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
                        <Button type="primary" htmlType="submit" loading={passwordForm.processing}>
                            修改密码
                        </Button>
                    </Form>
                </Card>
            </Flex>
        </AdminLayout>
    );
}
