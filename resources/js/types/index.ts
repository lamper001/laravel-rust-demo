export interface AuthUser {
    id: number;
    name: string;
    email: string;
    isActive: boolean;
    isSuperAdmin: boolean;
}

export interface MenuNode {
    id: number;
    parentId: number | null;
    title: string;
    code: string;
    path: string;
    icon: string | null;
    sortOrder: number;
    permissionCode: string | null;
    children: MenuNode[];
}

export interface AuthPageProps {
    [key: string]: unknown;
    auth?: {
        user: AuthUser | null;
        permissions: string[];
        menus: MenuNode[];
    };
    name?: string;
    status?: string | null;
}
