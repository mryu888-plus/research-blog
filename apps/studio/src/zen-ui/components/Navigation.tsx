import type { MouseEventHandler, ReactNode } from "react";
import { IconExternal } from "../icons";
import { MonoMeta, type MonoTone } from "./Typography";

export interface UnderlineTabItem<T extends string = string> {
  id: T;
  label: ReactNode;
  count?: number | string;
  countTone?: MonoTone;
}

export interface UnderlineTabsProps<T extends string = string> {
  items: readonly UnderlineTabItem<T>[];
  value: T;
  onChange: (id: T) => void;
  ariaLabel?: string;
  className?: string;
}

export function UnderlineTabs<T extends string = string>({
  items,
  value,
  onChange,
  ariaLabel,
  className = "",
}: UnderlineTabsProps<T>) {
  return (
    <div className={`zen-tabs${className ? ` ${className}` : ""}`} role="tablist" aria-label={ariaLabel}>
      {items.map((item) => (
        <button
          key={item.id}
          type="button"
          role="tab"
          aria-selected={item.id === value}
          className="zen-tab"
          onClick={() => onChange(item.id)}
        >
          <span>{item.label}</span>
          {item.count !== undefined && (
            <MonoMeta tone={item.countTone ?? "muted"}>{item.count}</MonoMeta>
          )}
        </button>
      ))}
    </div>
  );
}

export interface EditorialListProps {
  children: ReactNode;
  ariaLabel?: string;
  className?: string;
}

export function EditorialList({ children, ariaLabel, className = "" }: EditorialListProps) {
  return (
    <div className={`zen-editorial-list${className ? ` ${className}` : ""}`} aria-label={ariaLabel}>
      {children}
    </div>
  );
}

export interface EditorialRowProps {
  title: ReactNode;
  meta?: ReactNode;
  trailing?: ReactNode;
  disabled?: boolean;
  onClick?: () => void;
  onContextMenu?: MouseEventHandler<HTMLButtonElement>;
  className?: string;
}

export function EditorialRow({
  title,
  meta,
  trailing,
  disabled = false,
  onClick,
  onContextMenu,
  className = "",
}: EditorialRowProps) {
  return (
    <button
      type="button"
      disabled={disabled}
      onClick={onClick}
      onContextMenu={onContextMenu}
      className={`zen-editorial-row${className ? ` ${className}` : ""}`}
    >
      <span className="zen-editorial-row-main">
        <span className="zen-editorial-row-title">{title}</span>
        {meta !== undefined && <span className="zen-editorial-row-meta">{meta}</span>}
      </span>
      <span className="zen-editorial-row-arrow" aria-hidden="true">
        {trailing ?? <IconExternal size={15} />}
      </span>
    </button>
  );
}
