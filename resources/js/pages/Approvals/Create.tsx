import { Link, useForm } from '@inertiajs/react';
import { Button, Card, Checkbox, Flex, Form, Input, Radio, Space, Tag, Typography } from 'antd';

import AdminLayout from '../../layouts/AdminLayout';
import { DURATION_OPTIONS } from '../../lib/approval';
import type { AuthPageProps } from '../../types';
import type { Permission, Role } from '../../types/admin';
import type { Duration } from '../../types/approval';

interface Props extends AuthPageProps {
    roles: Role[];
    permissions: Permission[];
}

interface ApplicationForm {
    role_ids: number[];
    duration: Duration;
    reason: string;
}

interface PermissionGroup {
    parentId: number;
    parentName: string;
    children: Permission[];
}

function groupPermissions(rolePermissions: Permission[], allPermissions: Permission[]): PermissionGroup[] {
    const nameById = new Map(allPermissions.map((permission) => [permission.id, permission.name]));
    const groups = new Map<string, PermissionGroup>();

    for (const permission of rolePermissions) {
        if (permission.parent_id === null) {
            groups.set(`self:${permission.id}`, {
                parentId: permission.id,
                parentName: permission.name,
                children: [],
            });
            continue;
        }

        const key = `parent:${permission.parent_id}`;
        const group = groups.get(key) ?? {
            parentId: permission.parent_id,
            parentName: nameById.get(permission.parent_id) ?? '其他',
            children: [],
        };
        group.children.push(permission);
        groups.set(key, group);
    }

    return Array.from(groups.values());
}

export default function ApprovalsCreate({ roles, permissions }: Props) {
    const { data, setData, post, processing, errors } = useForm<ApplicationForm>({
        role_ids: [],
        duration: 'month1',
        reason: '',
    });

    const allRoleIds = roles.map((role) => role.id);
    const allSelected = roles.length > 0 && data.role_ids.length === roles.length;

    function submit() {
        post('/approvals');
    }

    function toggleAll() {
        setData('role_ids', allSelected ? [] : allRoleIds);
    }

    return (
        <AdminLayout title="发起权限申请">
            <Card style={{ maxWidth: 1000 }}>
                <Form layout="vertical" onFinish={submit}>
                    <Form.Item
                        label="申请角色"
                        validateStatus={errors.role_ids ? 'error' : undefined}
                        help={errors.role_ids}
                    >
                        {roles.length === 0 ? (
                            <Typography.Text type="secondary">暂无可申请的角色</Typography.Text>
                        ) : (
                            <Flex vertical gap={8}>
                                <Flex justify="space-between" align="center">
                                    <Typography.Text type="secondary">
                                        已选 {data.role_ids.length} 个角色
                                    </Typography.Text>
                                    <Button type="link" size="small" onClick={toggleAll}>
                                        {allSelected ? '清空' : '全选'}
                                    </Button>
                                </Flex>

                                <Checkbox.Group
                                    value={data.role_ids}
                                    onChange={(ids) => setData('role_ids', ids as number[])}
                                    style={{ width: '100%' }}
                                >
                                    <Flex vertical gap={12}>
                                        {roles.map((role) => (
                                            <Checkbox
                                                key={role.id}
                                                value={role.id}
                                                styles={{
                                                    root: { alignItems: 'flex-start' },
                                                    icon: { alignSelf: 'flex-start', marginTop: 3 },
                                                }}
                                            >
                                                <Flex vertical gap={4}>
                                                    <div>
                                                        <Typography.Text strong>{role.name}</Typography.Text>
                                                        {role.description && (
                                                            <Typography.Text type="secondary">
                                                                {' '}
                                                                · {role.description}
                                                            </Typography.Text>
                                                        )}
                                                    </div>
                                                    {role.permissions && role.permissions.length > 0 && (
                                                        <Flex vertical gap={4}>
                                                            {groupPermissions(role.permissions, permissions).map((group) => (
                                                                <Flex
                                                                    key={`${group.parentId}:${group.parentName}`}
                                                                    gap={4}
                                                                    wrap
                                                                    align="baseline"
                                                                >
                                                                    <Typography.Text type="secondary" style={{ fontSize: 12 }}>
                                                                        {group.parentName}
                                                                    </Typography.Text>
                                                                    {group.children.length === 0 ? (
                                                                        <Typography.Text type="secondary" style={{ fontSize: 12 }}>
                                                                            （全部）
                                                                        </Typography.Text>
                                                                    ) : (
                                                                        group.children.map((permission) => (
                                                                            <Tag key={permission.id}>{permission.name}</Tag>
                                                                        ))
                                                                    )}
                                                                </Flex>
                                                            ))}
                                                        </Flex>
                                                    )}
                                                </Flex>
                                            </Checkbox>
                                        ))}
                                    </Flex>
                                </Checkbox.Group>
                            </Flex>
                        )}
                    </Form.Item>

                    <Form.Item
                        label="有效期"
                        validateStatus={errors.duration ? 'error' : undefined}
                        help={errors.duration}
                    >
                        <Radio.Group
                            value={data.duration}
                            onChange={(event) => setData('duration', event.target.value)}
                            options={DURATION_OPTIONS}
                        />
                    </Form.Item>

                    <Form.Item
                        label="申请理由"
                        validateStatus={errors.reason ? 'error' : undefined}
                        help={errors.reason}
                    >
                        <Input.TextArea
                            rows={4}
                            value={data.reason}
                            onChange={(event) => setData('reason', event.target.value)}
                            placeholder="请说明申请该角色的用途"
                        />
                    </Form.Item>

                    <Space>
                        <Button type="primary" htmlType="submit" loading={processing}>
                            提交申请
                        </Button>
                        <Link href="/approvals">
                            <Button>返回</Button>
                        </Link>
                    </Space>
                </Form>
            </Card>
        </AdminLayout>
    );
}
