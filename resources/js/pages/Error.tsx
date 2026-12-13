import { Button, Result } from 'antd';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const statusMap: Record<number, '403' | '404' | '500'> = {
    403: '403',
    404: '404',
    500: '500',
};

export default function Error({ error }: Props) {
    return (
        <div
            style={{
                minHeight: '100vh',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                background: '#fff',
            }}
        >
            <Result
                status={statusMap[error.status] ?? 'error'}
                title={String(error.status)}
                subTitle={error.message}
                extra={
                    <Button type="primary" href="/">
                        返回首页
                    </Button>
                }
            />
        </div>
    );
}
