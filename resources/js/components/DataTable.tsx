import { CaretDownOutlined, CaretUpOutlined, SortAscendingOutlined } from '@ant-design/icons';
import { Table } from 'antd';
import type { TableProps } from 'antd';
import type { ReactNode } from 'react';

export interface Column<T> {
    key: string;
    label: string;
    render: (row: T) => ReactNode;
    sortable?: boolean;
}

interface Props<T extends { id: number }> {
    rows: T[];
    columns: Column<T>[];
    selected?: number[];
    onSelectionChange?: (ids: number[]) => void;
    sortKey?: string | null;
    sortDirection?: string | null;
    onSort?: (key: string) => void;
    pagination?: {
        current: number;
        pageSize: number;
        total: number;
        onChange: (page: number) => void;
    };
    empty?: string;
}

export default function DataTable<T extends { id: number }>({
    rows,
    columns,
    selected,
    onSelectionChange,
    sortKey,
    sortDirection,
    onSort,
    pagination,
    empty = '暂无数据',
}: Props<T>) {
    const antdColumns: TableProps<T>['columns'] = columns.map((column) => ({
        title:
            column.sortable && onSort
                ? sortableTitle(column.label, column.key, sortKey, sortDirection, onSort)
                : column.label,
        key: column.key,
        render: (_: unknown, row: T) => column.render(row),
    }));

    return (
        <Table<T>
            rowKey="id"
            columns={antdColumns}
            dataSource={rows}
            pagination={
                pagination
                    ? {
                          current: pagination.current,
                          pageSize: pagination.pageSize,
                          total: pagination.total,
                          showSizeChanger: false,
                          onChange: pagination.onChange,
                      }
                    : false
            }
            rowSelection={
                selected && onSelectionChange
                    ? {
                          selectedRowKeys: selected,
                          onChange: (keys) => onSelectionChange(keys.map(Number)),
                      }
                    : undefined
            }
            locale={{ emptyText: empty }}
        />
    );
}

function sortableTitle(
    label: string,
    key: string,
    sortKey: string | null | undefined,
    sortDirection: string | null | undefined,
    onSort: (key: string) => void,
): ReactNode {
    const active = sortKey === key;
    const icon = active ? (
        sortDirection === 'asc' ? (
            <CaretUpOutlined />
        ) : (
            <CaretDownOutlined />
        )
    ) : (
        <SortAscendingOutlined style={{ opacity: 0.35 }} />
    );

    return (
        <span style={{ cursor: 'pointer', userSelect: 'none' }} onClick={() => onSort(key)}>
            {label} {icon}
        </span>
    );
}
