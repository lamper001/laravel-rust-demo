import { Tag } from 'antd';

interface Props {
    active: boolean;
    activeLabel?: string;
    inactiveLabel?: string;
}

export default function StatusBadge({ active, activeLabel = '启用', inactiveLabel = '禁用' }: Props) {
    return <Tag color={active ? 'success' : 'error'}>{active ? activeLabel : inactiveLabel}</Tag>;
}
