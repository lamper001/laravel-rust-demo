import 'antd/dist/reset.css';
import '../css/app.css';
import { App as AntdApp, ConfigProvider } from 'antd';
import zhCN from 'antd/locale/zh_CN';
import { createInertiaApp, router } from '@inertiajs/react';

import { theme } from './lib/theme';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#1677ff',
    },
    withApp: (app) => (
        <ConfigProvider locale={zhCN} theme={theme}>
            <AntdApp>{app}</AntdApp>
        </ConfigProvider>
    ),
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
