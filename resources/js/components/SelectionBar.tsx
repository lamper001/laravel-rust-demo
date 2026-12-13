import { Alert, Button, Popconfirm, Space } from 'antd';

interface Props {
    count: number;
    canToggle: boolean;
    canDelete: boolean;
    onAction: (action: 'enable' | 'disable' | 'delete') => void;
}

export default function SelectionBar({ count, canToggle, canDelete, onAction }: Props) {
    if (count === 0) return null;

    return (
        <Alert
            type="info"
            showIcon
            title={`已选择 ${count} 项`}
            style={{ marginBottom: 16 }}
            action={
                <Space>
                    {canToggle && (
                        <>
                            <Button size="small" onClick={() => onAction('enable')}>
                                批量启用
                            </Button>
                            <Button size="small" onClick={() => onAction('disable')}>
                                批量禁用
                            </Button>
                        </>
                    )}
                    {canDelete && (
                        <Popconfirm
                            title="确认批量删除"
                            description={`确定删除所选 ${count} 项吗?此操作不可撤销。`}
                            onConfirm={() => onAction('delete')}
                        >
                            <Button size="small" danger>
                                批量删除
                            </Button>
                        </Popconfirm>
                    )}
                </Space>
            }
        />
    );
}
