import { Link, router, useForm } from '@inertiajs/react';
import { Button, Card, Flex, Form, Input, InputNumber, Popconfirm, Space, Switch, Table, Typography } from 'antd';
import { useState } from 'react';

import FormModal from '../../../components/FormModal';
import AdminLayout from '../../../layouts/AdminLayout';
import type { EnumGroup, EnumValue } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    group: EnumGroup;
}

interface GroupForm {
    code: string;
    name: string;
}

interface ValueForm {
    code: string;
    label: string;
    sort_order: number;
    is_enabled: boolean;
}

export default function EnumsEdit({ group }: Props) {
    const { data, setData, put, processing, errors } = useForm<GroupForm>({
        code: group.code,
        name: group.name,
    });

    const [valueOpen, setValueOpen] = useState(false);
    const [editing, setEditing] = useState<EnumValue | null>(null);

    const valueForm = useForm<ValueForm>({
        code: '',
        label: '',
        sort_order: 0,
        is_enabled: true,
    });

    function submitGroup() {
        put(`/admin/enums/${group.id}`);
    }

    function openCreateValue() {
        valueForm.reset();
        setEditing(null);
        setValueOpen(true);
    }

    function openEditValue(value: EnumValue) {
        valueForm.setData({
            code: value.code,
            label: value.label,
            sort_order: value.sort_order,
            is_enabled: value.is_enabled,
        });
        setEditing(value);
        setValueOpen(true);
    }

    function submitValue() {
        const options = { preserveScroll: true, onSuccess: () => setValueOpen(false) };

        if (editing) {
            valueForm.put(`/admin/enums/values/${editing.id}`, options);
        } else {
            valueForm.post(`/admin/enums/${group.id}/values`, options);
        }
    }

    const values = group.values ?? [];

    return (
        <AdminLayout title="编辑枚举">
            <Flex vertical gap={16} style={{ maxWidth: 880 }}>
                <Card title="基本信息">
                    <Form layout="vertical" onFinish={submitGroup}>
                        <Form.Item
                            label="枚举标识"
                            validateStatus={errors.code ? 'error' : undefined}
                            help={errors.code}
                        >
                            <Input
                                value={data.code}
                                disabled={group.is_system}
                                onChange={(event) => setData('code', event.target.value)}
                            />
                        </Form.Item>
                        <Form.Item
                            label="枚举名称"
                            validateStatus={errors.name ? 'error' : undefined}
                            help={errors.name}
                        >
                            <Input value={data.name} onChange={(event) => setData('name', event.target.value)} />
                        </Form.Item>
                        <Space wrap>
                            <Button type="primary" htmlType="submit" loading={processing}>
                                保存
                            </Button>
                            <Link href="/admin/enums">
                                <Button>返回</Button>
                            </Link>
                            {!group.is_system && (
                                <Popconfirm
                                    title="确认删除枚举"
                                    description="删除后其下所有枚举值也会一并删除,确定继续吗?"
                                    okText="删除"
                                    okButtonProps={{ danger: true }}
                                    onConfirm={() =>
                                        router.delete(`/admin/enums/${group.id}`, { preserveScroll: true })
                                    }
                                >
                                    <Button danger>删除枚举</Button>
                                </Popconfirm>
                            )}
                        </Space>
                    </Form>
                </Card>

                <Card
                    title="枚举值"
                    extra={
                        <Button type="primary" onClick={openCreateValue}>
                            新增枚举值
                        </Button>
                    }
                >
                    <Table<EnumValue>
                        rowKey="id"
                        dataSource={values}
                        pagination={false}
                        locale={{ emptyText: '暂无枚举值' }}
                        columns={[
                            { title: '标识', dataIndex: 'code' },
                            { title: '名称', dataIndex: 'label' },
                            { title: '排序', dataIndex: 'sort_order' },
                            {
                                title: '启用',
                                render: (_, value) => <Switch checked={value.is_enabled} disabled size="small" />,
                            },
                            {
                                title: '操作',
                                render: (_, value) => (
                                    <Space size="middle">
                                        <Typography.Link onClick={() => openEditValue(value)}>编辑</Typography.Link>
                                        <Popconfirm
                                            title="确认删除枚举值"
                                            okText="删除"
                                            okButtonProps={{ danger: true }}
                                            onConfirm={() =>
                                                router.delete(`/admin/enums/values/${value.id}`, {
                                                    preserveScroll: true,
                                                })
                                            }
                                        >
                                            <Typography.Link type="danger">删除</Typography.Link>
                                        </Popconfirm>
                                    </Space>
                                ),
                            },
                        ]}
                    />
                </Card>
            </Flex>

            <FormModal
                open={valueOpen}
                title={editing ? '编辑枚举值' : '新增枚举值'}
                onClose={() => setValueOpen(false)}
            >
                <Form layout="vertical" onFinish={submitValue}>
                    <Form.Item
                        label="枚举值标识"
                        validateStatus={valueForm.errors.code ? 'error' : undefined}
                        help={valueForm.errors.code}
                    >
                        <Input
                            value={valueForm.data.code}
                            onChange={(event) => valueForm.setData('code', event.target.value)}
                        />
                    </Form.Item>
                    <Form.Item
                        label="枚举值名称"
                        validateStatus={valueForm.errors.label ? 'error' : undefined}
                        help={valueForm.errors.label}
                    >
                        <Input
                            value={valueForm.data.label}
                            onChange={(event) => valueForm.setData('label', event.target.value)}
                        />
                    </Form.Item>
                    <Form.Item label="排序">
                        <InputNumber
                            min={0}
                            value={valueForm.data.sort_order}
                            onChange={(value) => valueForm.setData('sort_order', value ?? 0)}
                        />
                    </Form.Item>
                    <Form.Item label="启用">
                        <Switch
                            checked={valueForm.data.is_enabled}
                            onChange={(value) => valueForm.setData('is_enabled', value)}
                        />
                    </Form.Item>
                    <Button type="primary" htmlType="submit" loading={valueForm.processing} block>
                        {editing ? '保存' : '创建'}
                    </Button>
                </Form>
            </FormModal>
        </AdminLayout>
    );
}
