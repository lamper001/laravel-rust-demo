import { Link, useForm } from '@inertiajs/react';
import { Button, Card, Form, Input, Space } from 'antd';

import AdminLayout from '../../../layouts/AdminLayout';

interface WorkflowForm {
    name: string;
    code: string;
    description: string;
}

export default function WorkflowsCreate() {
    const { data, setData, post, processing, errors } = useForm<WorkflowForm>({
        name: '',
        code: '',
        description: '',
    });

    function submit() {
        post('/admin/workflows');
    }

    return (
        <AdminLayout title="新增流程">
            <Card style={{ maxWidth: 720 }}>
                <Form layout="vertical" onFinish={submit}>
                    <Form.Item label="流程名称" validateStatus={errors.name ? 'error' : undefined} help={errors.name}>
                        <Input value={data.name} onChange={(event) => setData('name', event.target.value)} />
                    </Form.Item>

                    <Form.Item label="流程标识" validateStatus={errors.code ? 'error' : undefined} help={errors.code}>
                        <Input
                            value={data.code}
                            onChange={(event) => setData('code', event.target.value)}
                            placeholder="如 role_application_default"
                        />
                    </Form.Item>

                    <Form.Item
                        label="说明"
                        validateStatus={errors.description ? 'error' : undefined}
                        help={errors.description}
                    >
                        <Input.TextArea
                            rows={3}
                            value={data.description}
                            onChange={(event) => setData('description', event.target.value)}
                        />
                    </Form.Item>

                    <Space>
                        <Button type="primary" htmlType="submit" loading={processing}>
                            保存
                        </Button>
                        <Link href="/admin/workflows">
                            <Button>返回</Button>
                        </Link>
                    </Space>
                </Form>
            </Card>
        </AdminLayout>
    );
}
