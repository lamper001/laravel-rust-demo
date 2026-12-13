import { router, usePage } from '@inertiajs/react';
import { Button, Card, Flex, Modal, Popconfirm, Space, Table, Tag, Typography } from 'antd';
import { useState } from 'react';

import SearchToolbar from '../../../components/SearchToolbar';
import AdminLayout from '../../../layouts/AdminLayout';
import { can } from '../../../lib/permissions';
import type { CacheEntry, CacheStore, ListFilters } from '../../../types/admin';
import type { AuthPageProps } from '../../../types';

interface Props extends AuthPageProps {
    stores: CacheStore[];
    entries: CacheEntry[];
    filters: ListFilters;
}

function pretty(value: string): string {
    try {
        return JSON.stringify(JSON.parse(value), null, 2);
    } catch {
        return value;
    }
}

export default function CacheIndex({ stores, entries, filters }: Props) {
    const permissions = usePage<AuthPageProps>().props.auth?.permissions ?? [];
    const [detail, setDetail] = useState<CacheEntry | null>(null);

    return (
        <AdminLayout title="缓存管理">
            <Flex vertical gap={16}>
                <Card title="缓存存储">
                    <Table<CacheStore>
                        rowKey="name"
                        dataSource={stores}
                        pagination={false}
                        locale={{ emptyText: '暂无缓存存储' }}
                        columns={[
                            { title: '存储', dataIndex: 'name' },
                            {
                                title: '默认',
                                render: (_, store) => (store.is_default ? <Tag color="blue">默认</Tag> : '—'),
                            },
                            {
                                title: '操作',
                                render: (_, store) =>
                                    can(permissions, 'cache.clear') && (
                                        <Popconfirm
                                            title="确认清空缓存"
                                            description={`清空存储 ${store.name} 的全部缓存?`}
                                            okText="清空"
                                            okButtonProps={{ danger: true }}
                                            onConfirm={() =>
                                                router.post(
                                                    `/admin/cache/${store.name}/clear`,
                                                    {},
                                                    { preserveScroll: true },
                                                )
                                            }
                                        >
                                            <Button danger size="small">
                                                清空
                                            </Button>
                                        </Popconfirm>
                                    ),
                            },
                        ]}
                    />
                </Card>

                <Card title="缓存数据">
                    <div style={{ marginBottom: 16 }}>
                        <SearchToolbar action="/admin/cache" filters={filters} placeholder="按缓存键搜索" />
                    </div>

                    <Table<CacheEntry>
                        rowKey="key"
                        dataSource={entries}
                        pagination={false}
                        locale={{ emptyText: '暂无缓存数据' }}
                        columns={[
                            {
                                title: '键',
                                dataIndex: 'key',
                                render: (key) => <Typography.Text code>{key}</Typography.Text>,
                            },
                            {
                                title: '值',
                                dataIndex: 'value',
                                render: (value: string) => (
                                    <Typography.Text type="secondary" ellipsis style={{ maxWidth: 480 }}>
                                        {value}
                                    </Typography.Text>
                                ),
                            },
                            {
                                title: '操作',
                                width: 140,
                                render: (_, entry) => (
                                    <Space size="middle">
                                        <Typography.Link onClick={() => setDetail(entry)}>详情</Typography.Link>
                                        {can(permissions, 'cache.clear') && (
                                            <Popconfirm
                                                title="确认删除缓存"
                                                description={`删除缓存键 ${entry.key} 吗?`}
                                                okText="删除"
                                                okButtonProps={{ danger: true }}
                                                onConfirm={() =>
                                                    router.post(
                                                        '/admin/cache/keys/delete',
                                                        { key: entry.key },
                                                        { preserveScroll: true },
                                                    )
                                                }
                                            >
                                                <Typography.Link type="danger">删除</Typography.Link>
                                            </Popconfirm>
                                        )}
                                    </Space>
                                ),
                            },
                        ]}
                    />
                </Card>
            </Flex>

            <Modal open={detail !== null} title="缓存详情" footer={null} onCancel={() => setDetail(null)} width={720}>
                {detail && (
                    <>
                        <Typography.Paragraph strong style={{ marginBottom: 4 }}>
                            键
                        </Typography.Paragraph>
                        <Typography.Paragraph code style={{ wordBreak: 'break-all' }}>
                            {detail.key}
                        </Typography.Paragraph>
                        <Typography.Paragraph strong style={{ marginTop: 16, marginBottom: 4 }}>
                            值
                        </Typography.Paragraph>
                        <pre
                            style={{
                                background: '#fafafa',
                                padding: 12,
                                borderRadius: 6,
                                overflow: 'auto',
                                maxHeight: 400,
                                margin: 0,
                            }}
                        >
                            {pretty(detail.value)}
                        </pre>
                    </>
                )}
            </Modal>
        </AdminLayout>
    );
}
