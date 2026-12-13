export function can(permissions: string[] | undefined, code: string): boolean {
    return permissions?.includes('*') === true || permissions?.includes(code) === true;
}
