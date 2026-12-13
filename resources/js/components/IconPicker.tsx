import { Button, Popover, Tooltip, theme } from 'antd';
import { useState } from 'react';
import type { CSSProperties, ReactNode } from 'react';

import { ICON_NAMES, menuIconComponent } from '../lib/icons';

interface Props {
    value: string;
    onChange: (value: string) => void;
    disabled?: boolean;
}

export default function IconPicker({ value, onChange, disabled }: Props) {
    const { token } = theme.useToken();
    const [open, setOpen] = useState(false);

    const CurrentIcon = value ? menuIconComponent('', value) : null;

    const select = (name: string) => {
        onChange(name);
        setOpen(false);
    };

    const cellStyle = (selected: boolean): CSSProperties => ({
        width: 72,
        height: 60,
        display: 'flex',
        flexDirection: 'column',
        alignItems: 'center',
        justifyContent: 'center',
        gap: 4,
        padding: '4px 2px',
        cursor: 'pointer',
        border: `1px solid ${selected ? token.colorPrimary : token.colorBorder}`,
        borderRadius: token.borderRadius,
        background: selected ? token.colorPrimaryBg : token.colorBgContainer,
        color: selected ? token.colorPrimary : token.colorTextSecondary,
        fontSize: 20,
    });

    const cell = (name: string, label: string, node?: ReactNode) => (
        <Tooltip title={label} key={name}>
            <div role="button" tabIndex={0} onClick={() => select(name)} style={cellStyle(value === name)}>
                {node ?? <span style={{ fontSize: 20, lineHeight: 1 }}>—</span>}
                <span
                    style={{
                        fontSize: 10,
                        lineHeight: 1.2,
                        maxWidth: 68,
                        overflow: 'hidden',
                        textOverflow: 'ellipsis',
                        whiteSpace: 'nowrap',
                    }}
                >
                    {label}
                </span>
            </div>
        </Tooltip>
    );

    const content = (
        <div
            style={{
                display: 'flex',
                flexWrap: 'wrap',
                gap: 8,
                width: 336,
                maxHeight: 360,
                overflowY: 'auto',
                paddingRight: 4,
            }}
        >
            {cell('', '无图标')}
            {ICON_NAMES.map((name) => {
                const Icon = menuIconComponent('', name);
                return cell(name, name, <Icon />);
            })}
        </div>
    );

    return (
        <Popover trigger="click" placement="rightTop" open={open} onOpenChange={setOpen} content={content}>
            <Button
                disabled={disabled}
                icon={CurrentIcon ? <CurrentIcon /> : <span style={{ fontSize: 14 }}>—</span>}
                style={{ minWidth: 140 }}
            >
                {value || '无图标'}
            </Button>
        </Popover>
    );
}
