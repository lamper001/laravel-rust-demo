import { router } from '@inertiajs/react';
import { Button, Form, Input, Select, Space } from 'antd';

import type { ListFilters, SelectOption } from '../types/admin';

interface Props {
    action: string;
    filters: ListFilters;
    placeholder?: string;
    sortOptions?: SelectOption[];
    filterName?: 'action' | 'event' | 'status';
    filterOptions?: SelectOption[];
}

export default function SearchToolbar({
    action,
    filters,
    placeholder = '搜索…',
    sortOptions = [],
    filterName = 'action',
    filterOptions = [],
}: Props) {
    const filterValue = filters[filterName];

    function submit(values: Record<string, string | undefined>) {
        const params: Record<string, string> = { page: '1' };

        if (values.search) params.search = values.search;
        if (values.sort) params.sort = values.sort;
        if (values.direction) params.direction = values.direction;
        if (filterOptions.length > 0 && values[filterName]) params[filterName] = values[filterName] as string;

        router.get(action, params, { preserveState: true, preserveScroll: true });
    }

    function reset() {
        router.get(action, {}, { preserveState: true, preserveScroll: true });
    }

    return (
        <Form
            layout="inline"
            onFinish={submit}
            initialValues={{
                search: filters.search ?? '',
                sort: filters.sort ?? sortOptions[0]?.value,
                direction: filters.direction ?? 'desc',
                [filterName]: filterValue ?? '',
            }}
        >
            <Form.Item name="search">
                <Input placeholder={placeholder} allowClear style={{ width: 200 }} />
            </Form.Item>

            {sortOptions.length > 0 && (
                <Form.Item name="sort" label="排序">
                    <Select options={sortOptions} style={{ width: 120 }} />
                </Form.Item>
            )}

            {sortOptions.length > 0 && (
                <Form.Item name="direction" label="方向">
                    <Select
                        options={[
                            { value: 'asc', label: '升序' },
                            { value: 'desc', label: '降序' },
                        ]}
                        style={{ width: 100 }}
                    />
                </Form.Item>
            )}

            {filterOptions.length > 0 && (
                <Form.Item name={filterName} label="筛选">
                    <Select
                        allowClear
                        options={[{ value: '', label: '全部' }, ...filterOptions]}
                        style={{ width: 150 }}
                    />
                </Form.Item>
            )}

            <Form.Item>
                <Space>
                    <Button type="primary" htmlType="submit">
                        查询
                    </Button>
                    <Button onClick={reset}>重置</Button>
                </Space>
            </Form.Item>
        </Form>
    );
}
