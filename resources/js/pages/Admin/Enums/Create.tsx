import { Link, useForm } from '@inertiajs/react';
import { Button, Card, Form, Input, Space } from 'antd';

import AdminLayout from '../../../layouts/AdminLayout';

interface EnumGroupForm {
    code: string;
    name: string;
}

export default function EnumsCreate() {
    const { data, setData, post, processing, errors } = useForm<EnumGroupForm>({
        code: '',
        name: '',
    });

    function submit() {
        post('/admin/enums');
    }

    return (
        <AdminLayout title="新增枚举">
            <Card style={{ maxWidth: 720 }}>
                <Form layout="vertical" onFinish={submit}>
                    <Form.Item label="枚举标识" validateStatus={errors.code ? 'error' : undefined} help={errors.code}>
                        <Input
                            value={data.code}
                            onChange={(event) => setData('code', event.target.value)}
                            placeholder="如 order_status"
                        />
                    </Form.Item>
                    <Form.Item label="枚举名称" validateStatus={errors.name ? 'error' : undefined} help={errors.name}>
                        <Input
                            value={data.name}
                            onChange={(event) => setData('name', event.target.value)}
                            placeholder="如 订单状态"
                        />
                    </Form.Item>
                    <Space>
                        <Button type="primary" htmlType="submit" loading={processing}>
                            保存
                        </Button>
                        <Link href="/admin/enums">
                            <Button>返回</Button>
                        </Link>
                    </Space>
                </Form>
            </Card>
        </AdminLayout>
    );
}
