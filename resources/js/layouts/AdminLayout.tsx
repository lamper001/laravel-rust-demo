import { Head, Link, router, usePage } from '@inertiajs/react';
import { Avatar, Breadcrumb, Button, Dropdown, Layout, Menu, Space, theme as antdTheme, type MenuProps } from 'antd';
import { LogoutOutlined, MenuFoldOutlined, MenuUnfoldOutlined, UserOutlined } from '@ant-design/icons';
import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';

import Toast from '../components/Toast';
import { menuIconComponent } from '../lib/icons';
import { can } from '../lib/permissions';
import type { AuthPageProps, MenuNode } from '../types';

const { Header, Sider, Content } = Layout;

interface Props {
    title: string;
    children: ReactNode;
}

interface IndicatorRect {
    top: number;
    left: number;
    width: number;
    height: number;
}

// Persists the last selected-menu position across Inertia navigations so the
// highlight can slide from the previous item to the next instead of jumping.
let lastIndicator: IndicatorRect | null = null;

export default function AdminLayout({ title, children }: Props) {
    const page = usePage<AuthPageProps>();
    const { auth, name } = page.props;
    const user = auth?.user ?? null;
    const permissions = auth?.permissions ?? [];
    const menus = auth?.menus ?? [];
    const [collapsed, setCollapsed] = useState<boolean>(() => {
        if (typeof window === 'undefined') return false;
        return localStorage.getItem('admin:sidebar:collapsed') === '1';
    });
    const { token } = antdTheme.useToken();
    const [avatarVersion, setAvatarVersion] = useState(0);

    useEffect(() => {
        const bumpAvatar = () => setAvatarVersion((version) => version + 1);
        window.addEventListener('avatar:updated', bumpAvatar);
        return () => window.removeEventListener('avatar:updated', bumpAvatar);
    }, []);

    const currentPath = page.url.split('?')[0];
    const chain = useMemo(() => findMenuPath(menus, currentPath), [menus, currentPath]);
    const menuItems = useMemo(() => buildMenuItems(menus, permissions), [menus, permissions]);
    const breadcrumbItems = useMemo(() => buildBreadcrumbs(chain, currentPath, title), [chain, currentPath, title]);
    const activeMenu = chain[chain.length - 1];
    const selectedKey = activeMenu && activeMenu.children.length === 0 ? activeMenu.path : currentPath;

    const menuRef = useRef<HTMLDivElement>(null);
    const [indicator, setIndicator] = useState<IndicatorRect | null>(lastIndicator);
    const [openKeys, setOpenKeys] = useState<string[]>(() =>
        collapsed ? [] : chain.slice(0, -1).map((menu) => menu.code),
    );

    useEffect(() => {
        localStorage.setItem('admin:sidebar:collapsed', collapsed ? '1' : '0');
    }, [collapsed]);

    // Collapsed mode has no inline submenus; keep openKeys empty there so the
    // submenu never flashes open on mount. Re-open the current section on expand.
    useEffect(() => {
        if (collapsed) {
            setOpenKeys((prev) => (prev.length === 0 ? prev : []));
            return;
        }

        const ancestors = chain.slice(0, -1).map((menu) => menu.code);
        setOpenKeys((prev) =>
            ancestors.every((key) => prev.includes(key)) ? prev : [...new Set([...prev, ...ancestors])],
        );
    }, [collapsed, chain]);

    useEffect(() => {
        if (collapsed) {
            setIndicator(null);
            return;
        }

        // The selected item is visible only while all its ancestor submenus are open.
        // Hide the indicator immediately when a parent menu collapses instead of
        // measuring a mid-animation position.
        const ancestors = chain.slice(0, -1).map((menu) => menu.code);
        if (!ancestors.every((code) => openKeys.includes(code))) {
            lastIndicator = null;
            setIndicator(null);
            return;
        }

        const measure = () => {
            const container = menuRef.current;
            if (!container) return;

            const selected = container.querySelector('.ant-menu-item-selected') as HTMLElement | null;
            if (!selected) {
                lastIndicator = null;
                setIndicator(null);
                return;
            }

            const containerRect = container.getBoundingClientRect();
            const rect = selected.getBoundingClientRect();
            const next: IndicatorRect = {
                top: rect.top - containerRect.top,
                left: rect.left - containerRect.left,
                width: rect.width,
                height: rect.height,
            };

            lastIndicator = next;
            setIndicator(next);
        };

        measure();

        // Inline submenus animate open (~0.2s); re-measure once they settle so the
        // highlight lands on the selected item instead of a mid-animation position.
        const timer = window.setTimeout(measure, 300);

        return () => window.clearTimeout(timer);
    }, [currentPath, collapsed, openKeys, menus, chain]);

    const userMenu: MenuProps['items'] = [
        {
            key: 'profile',
            icon: <UserOutlined />,
            label: <Link href="/profile">个人资料</Link>,
        },
        {
            key: 'logout',
            icon: <LogoutOutlined />,
            label: (
                <a
                    href="/logout"
                    onClick={(event) => {
                        event.preventDefault();
                        router.post('/logout');
                    }}
                >
                    退出登录
                </a>
            ),
        },
    ];

    return (
        <Layout style={{ minHeight: '100vh' }}>
            <Head title={`${title} - ${name ?? '管理后台'}`} />
            <Toast />

            <Sider collapsible collapsed={collapsed} trigger={null} width={220}>
                <div
                    style={{
                        height: 64,
                        display: 'flex',
                        alignItems: 'center',
                        justifyContent: 'center',
                        color: '#fff',
                        fontSize: collapsed ? 18 : 15,
                        fontWeight: 600,
                        whiteSpace: 'nowrap',
                        overflow: 'hidden',
                    }}
                >
                    {collapsed ? `${name}` : `${name ?? '应用'} · 管理后台`}
                </div>

                <div ref={menuRef} className={`sider-menu${collapsed ? ' is-collapsed' : ''}`}>
                    {!collapsed && indicator && (
                        <span
                            className="menu-indicator"
                            style={{
                                top: indicator.top,
                                left: indicator.left,
                                width: indicator.width,
                                height: indicator.height,
                                backgroundColor: token.colorPrimary,
                            }}
                        />
                    )}
                    <Menu
                        theme="dark"
                        mode="inline"
                        items={menuItems}
                        selectedKeys={[selectedKey]}
                        openKeys={openKeys}
                        onOpenChange={(keys) => setOpenKeys(keys as string[])}
                    />
                </div>
            </Sider>

            <Layout>
                <Header
                    style={{
                        padding: '0 16px',
                        background: token.colorBgContainer,
                        display: 'flex',
                        alignItems: 'center',
                        justifyContent: 'space-between',
                    }}
                >
                    <Space size="middle">
                        <Button
                            type="text"
                            icon={collapsed ? <MenuUnfoldOutlined /> : <MenuFoldOutlined />}
                            onClick={() => setCollapsed((value) => !value)}
                        />
                        <Breadcrumb items={breadcrumbItems} />
                    </Space>

                    <Dropdown menu={{ items: userMenu }}>
                        <Space style={{ cursor: 'pointer' }}>
                            <Avatar size="small" src={`/profile/avatar?v=${avatarVersion}`} icon={<UserOutlined />} />
                            <span>{user?.name ?? '未登录'}</span>
                        </Space>
                    </Dropdown>
                </Header>

                <Content style={{ padding: 24, overflow: 'auto' }}>{children}</Content>
            </Layout>
        </Layout>
    );
}

function buildMenuItems(menus: MenuNode[], permissions: string[]): MenuProps['items'] {
    return menus
        .filter((menu) => !menu.permissionCode || can(permissions, menu.permissionCode))
        .map((menu) => {
            const Icon = menuIconComponent(menu.code, menu.icon);

            if (menu.children.length > 0) {
                return {
                    key: menu.code,
                    icon: <Icon />,
                    label: menu.title,
                    children: buildMenuItems(menu.children, permissions),
                };
            }

            return {
                key: menu.path,
                icon: <Icon />,
                label: <Link href={menu.path}>{menu.title}</Link>,
            };
        });
}

function findMenuPath(menus: MenuNode[], path: string): MenuNode[] {
    let best: MenuNode[] = [];

    for (const menu of menus) {
        if (path !== menu.path && !path.startsWith(`${menu.path}/`)) continue;

        const child = findMenuPath(menu.children, path);
        const candidate = [menu, ...child];

        if (candidate.length > best.length) best = candidate;
    }

    return best;
}

function buildBreadcrumbs(chain: MenuNode[], currentPath: string, title: string): { title: ReactNode }[] {
    const crumbs: { title: ReactNode }[] = [];

    if (currentPath !== '/dashboard') {
        crumbs.push({ title: <Link href="/dashboard">首页</Link> });
    }

    const lastMenu = chain[chain.length - 1];
    const hasPageCrumb = !lastMenu || currentPath !== lastMenu.path;

    chain.forEach((menu, index) => {
        const isGroup = menu.children.length > 0;
        const isLast = index === chain.length - 1 && !hasPageCrumb;

        crumbs.push({
            title: isGroup || isLast ? menu.title : <Link href={menu.path}>{menu.title}</Link>,
        });
    });

    if (hasPageCrumb) {
        crumbs.push({ title });
    }

    return crumbs;
}
