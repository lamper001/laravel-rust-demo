import { Modal } from 'antd';
import type { ReactNode } from 'react';

interface Props {
    open: boolean;
    title: string;
    children: ReactNode;
    onClose: () => void;
}

export default function FormModal({ open, title, children, onClose }: Props) {
    return (
        <Modal open={open} title={title} onCancel={onClose} footer={null} destroyOnHidden>
            {children}
        </Modal>
    );
}
