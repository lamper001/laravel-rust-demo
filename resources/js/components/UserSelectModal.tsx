import { router } from '@inertiajs/react';
import { Modal, Select } from 'antd';
import { useEffect, useState } from 'react';

import { userOptionLabel } from '../lib/approval';
import type { UserOption } from '../types/approval';

interface Props {
    open: boolean;
    mode: 'transfer' | 'add';
    taskId: number;
    users: UserOption[];
    onClose: () => void;
}

export default function UserSelectModal({ open, mode, taskId, users, onClose }: Props) {
    const [selected, setSelected] = useState<number[]>([]);

    useEffect(() => {
        if (open) setSelected([]);
    }, [open]);

    function submit() {
        if (selected.length === 0) return;

        const options = { preserveScroll: true, onSuccess: onClose };
        if (mode === 'transfer') {
            router.post(`/approval-tasks/${taskId}/transfer`, { to_user_ids: selected }, options);
        } else {
            router.post(`/approval-tasks/${taskId}/add-signers`, { user_ids: selected }, options);
        }
    }

    return (
        <Modal
            open={open}
            destroyOnHidden
            title={mode === 'transfer' ? '转交' : '加签'}
            onOk={submit}
            onCancel={onClose}
            okText="确定"
            okButtonProps={{ disabled: selected.length === 0 }}
        >
            <Select
                mode="multiple"
                style={{ width: '100%' }}
                showSearch={{ optionFilterProp: 'label' }}
                placeholder={mode === 'transfer' ? '选择要转交给的用户' : '选择要加签的用户'}
                value={selected}
                onChange={(value) => setSelected(value as number[])}
                options={users.map((user) => ({ value: user.id, label: userOptionLabel(user) }))}
            />
        </Modal>
    );
}
