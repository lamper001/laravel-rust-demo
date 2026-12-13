import { App } from 'antd';
import { usePage } from '@inertiajs/react';
import { useEffect } from 'react';

export default function Toast() {
    const { message } = App.useApp();
    const { toast } = usePage().flash;

    useEffect(() => {
        if (typeof toast === 'string' && toast) {
            message.success(toast);
        }
    }, [toast, message]);

    return null;
}
