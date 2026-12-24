import type { ReactNode } from "react";
import { createPortal } from "react-dom";

export type DotTone = "accent" | "draft" | "ok" | "warn" | "error" | "info";

export interface StatusDotProps {
  tone?: DotTone;
  title?: string;
  className?: string;
}

export function StatusDot({ tone = "accent", title, className = "" }: StatusDotProps) {
  return (
    <span
      className={`zen-dot zen-dot--${tone}${className ? ` ${className}` : ""}`}
      title={title}
      aria-hidden={!title}
    />
  );
}

export type BadgeTone = "neutral" | "accent" | "ok" | "warn" | "error" | "info";

export interface BadgeProps {
  tone?: BadgeTone;
  children: ReactNode;
  className?: string;
}

export function Badge({ tone = "neutral", children, className = "" }: BadgeProps) {
  const toneClass = tone === "neutral" ? "" : ` zen-badge--${tone}`;
  return <span className={`zen-badge${toneClass}${className ? ` ${className}` : ""}`}>{children}</span>;
}

export type BannerTone = "neutral" | "accent" | "warn" | "error";

export interface BannerProps {
  tone?: BannerTone;
  boxed?: boolean;
  actions?: ReactNode;
  role?: "status" | "alert";
  children: ReactNode;
  className?: string;
}

export function Banner({
  tone = "neutral",
  boxed = false,
  actions,
  role = "status",
  children,
  className = "",
}: BannerProps) {
  const classes = [
    "zen-banner",
    tone !== "neutral" ? `zen-banner--${tone}` : "",
    boxed ? "zen-banner--boxed" : "",
    className,
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <div className={classes} role={role}>
      <div className="zen-banner-body">{children}</div>
      {actions && <div className="zen-banner-actions">{actions}</div>}
    </div>
  );
}

export interface ProgressLineProps {
  width?: number | string;
  label?: string;
  className?: string;
}

export function ProgressLine({ width = 140, label = "加载中", className = "" }: ProgressLineProps) {
  return (
    <div
      className={`zen-progress-line${className ? ` ${className}` : ""}`}
      style={{ width }}
      role="progressbar"
      aria-label={label}
    />
  );
}

export interface ToastProps {
  message: string | null;
  className?: string;
}

export function Toast({ message, className = "" }: ToastProps) {
  if (!message) return null;
  return createPortal(
    <div className={`zen-toast${className ? ` ${className}` : ""}`} role="status" aria-live="polite">
      {message}
    </div>,
    document.body
  );
}

export interface EmptyStateProps {
  glyph?: ReactNode;
  title?: ReactNode;
  description?: ReactNode;
  action?: ReactNode;
  fill?: boolean;
  className?: string;
}

export function EmptyState({
  glyph,
  title,
  description,
  action,
  fill = false,
  className = "",
}: EmptyStateProps) {
  return (
    <div className={`zen-empty${fill ? " zen-empty--fill" : ""}${className ? ` ${className}` : ""}`}>
      {glyph && <div className="zen-empty-glyph">{glyph}</div>}
      {title && <div className="zen-empty-title">{title}</div>}
      {description && <div className="zen-empty-desc">{description}</div>}
      {action}
    </div>
  );
}
