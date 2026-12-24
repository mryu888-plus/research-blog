import type { MouseEventHandler, ReactNode } from "react";
import { SectionHeading } from "./Typography";

export interface AppBarProps {
  left?: ReactNode;
  center?: ReactNode;
  right?: ReactNode;
  onContextMenu?: MouseEventHandler<HTMLElement>;
  className?: string;
}

export function AppBar({ left, center, right, onContextMenu, className = "" }: AppBarProps) {
  return (
    <header
      className={`zen-appbar${className ? ` ${className}` : ""}`}
      onContextMenu={onContextMenu}
    >
      <div className="zen-appbar-left">{left}</div>
      <div className="zen-appbar-center">{center}</div>
      <div className="zen-appbar-right">{right}</div>
    </header>
  );
}

export function AppBarDivider() {
  return <span className="zen-appbar-divider" aria-hidden="true" />;
}

export interface PaneHeaderProps {
  left?: ReactNode;
  right?: ReactNode;
  className?: string;
}

export function PaneHeader({ left, right, className = "" }: PaneHeaderProps) {
  return (
    <div className={`zen-pane-header${className ? ` ${className}` : ""}`}>
      {left}
      {right && <div className="zen-pane-header-actions">{right}</div>}
    </div>
  );
}

export interface SplitHandleProps {
  dragging?: boolean;
  label: string;
  onMouseDown: MouseEventHandler<HTMLDivElement>;
  className?: string;
}

export function SplitHandle({
  dragging = false,
  label,
  onMouseDown,
  className = "",
}: SplitHandleProps) {
  return (
    <div
      className={`zen-split-handle${dragging ? " is-dragging" : ""}${className ? ` ${className}` : ""}`}
      onMouseDown={onMouseDown}
      role="separator"
      aria-orientation="vertical"
      aria-label={label}
    />
  );
}

export interface StatusBarProps {
  left?: ReactNode;
  right?: ReactNode;
  className?: string;
}

export function StatusBar({ left, right, className = "" }: StatusBarProps) {
  return (
    <footer className={`zen-statusbar${className ? ` ${className}` : ""}`}>
      <div className="zen-statusbar-group">{left}</div>
      <div className="zen-statusbar-group">{right}</div>
    </footer>
  );
}

export interface StatusBarButtonProps {
  active?: boolean;
  onClick?: () => void;
  title?: string;
  children: ReactNode;
}

export function StatusBarButton({ active = false, onClick, title, children }: StatusBarButtonProps) {
  return (
    <button
      type="button"
      className={`zen-statusbar-btn${active ? " is-active" : ""}`}
      onClick={onClick}
      title={title}
    >
      {children}
    </button>
  );
}

export interface TreeRowProps {
  label: ReactNode;
  leading?: ReactNode;
  meta?: ReactNode;
  actions?: ReactNode;
  selected?: boolean;
  variant?: "item" | "heading" | "group";
  indent?: number;
  title?: string;
  onClick?: () => void;
  onContextMenu?: MouseEventHandler<HTMLDivElement>;
  className?: string;
}

export function TreeRow({
  label,
  leading,
  meta,
  actions,
  selected = false,
  variant = "item",
  indent = 8,
  title,
  onClick,
  onContextMenu,
  className = "",
}: TreeRowProps) {
  const classes = [
    "zen-tree-row",
    variant === "heading" ? "zen-tree-row--heading" : "",
    variant === "group" ? "zen-tree-row--group" : "",
    selected ? "is-selected" : "",
    actions ? "has-actions" : "",
    className,
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <div
      className={classes}
      style={{ paddingLeft: indent }}
      role="button"
      tabIndex={0}
      title={title}
      onClick={onClick}
      onContextMenu={onContextMenu}
      onKeyDown={(e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          onClick?.();
        }
      }}
    >
      {leading && <span className="zen-tree-row-leading">{leading}</span>}
      <span className="zen-tree-row-label">{label}</span>
      {meta && <span className="zen-tree-row-meta">{meta}</span>}
      {actions && (
        <span className="zen-tree-row-actions" onClick={(e) => e.stopPropagation()}>
          {actions}
        </span>
      )}
    </div>
  );
}

export interface InspectorProps {
  children: ReactNode;
  className?: string;
}

export function Inspector({ children, className = "" }: InspectorProps) {
  return <div className={`zen-inspector${className ? ` ${className}` : ""}`}>{children}</div>;
}

export interface InspectorSectionProps {
  title: string;
  count?: number | string;
  emptyText?: string;
  isEmpty?: boolean;
  children?: ReactNode;
}

export function InspectorSection({
  title,
  count,
  emptyText,
  isEmpty = false,
  children,
}: InspectorSectionProps) {
  return (
    <section className="zen-inspector-section">
      <SectionHeading title={title} meta={count} compact />
      {isEmpty && emptyText ? <div className="zen-inspector-empty">{emptyText}</div> : children}
    </section>
  );
}

export interface InspectorItemProps {
  title: ReactNode;
  meta?: ReactNode;
  tone?: "default" | "warn" | "error";
  indent?: number;
  onClick?: () => void;
  onContextMenu?: MouseEventHandler<HTMLButtonElement>;
}

export function InspectorItem({
  title,
  meta,
  tone = "default",
  indent = 8,
  onClick,
  onContextMenu,
}: InspectorItemProps) {
  const titleColor =
    tone === "error"
      ? "var(--editor-error)"
      : tone === "warn"
        ? "var(--editor-warning)"
        : undefined;

  return (
    <button
      type="button"
      className="zen-inspector-item"
      style={{ paddingLeft: indent }}
      onClick={onClick}
      onContextMenu={onContextMenu}
    >
      <span style={titleColor ? { color: titleColor } : undefined}>{title}</span>
      {meta && <span className="zen-inspector-item-meta">{meta}</span>}
    </button>
  );
}
