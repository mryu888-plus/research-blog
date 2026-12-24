import type { ReactNode } from "react";
import { IconExternal } from "../icons";

export interface BrandMarkProps {
  name: string;
  slash?: string;
  onClick?: () => void;
  title?: string;
  className?: string;
}

export function BrandMark({
  name,
  slash = "/",
  onClick,
  title,
  className = "",
}: BrandMarkProps) {
  const content = (
    <>
      <span className="zen-brand-slash" aria-hidden="true">
        {slash}
      </span>
      <span className="zen-brand-name">{name}</span>
    </>
  );

  if (onClick) {
    return (
      <button
        type="button"
        className={`zen-brand${className ? ` ${className}` : ""}`}
        onClick={onClick}
        title={title}
      >
        {content}
      </button>
    );
  }

  return (
    <div className={`zen-brand${className ? ` ${className}` : ""}`} title={title}>
      {content}
    </div>
  );
}

export interface EyebrowProps {
  mark?: string;
  children: ReactNode;
  className?: string;
}

export function Eyebrow({ mark, children, className = "" }: EyebrowProps) {
  return (
    <p className={`zen-eyebrow${className ? ` ${className}` : ""}`}>
      {mark && <span className="zen-eyebrow-mark">{mark}</span>}
      <span>{children}</span>
    </p>
  );
}

export interface SectionHeadingProps {
  title: ReactNode;
  mark?: string;
  meta?: ReactNode;
  actions?: ReactNode;
  compact?: boolean;
  className?: string;
}

export function SectionHeading({
  title,
  mark,
  meta,
  actions,
  compact = false,
  className = "",
}: SectionHeadingProps) {
  return (
    <div
      className={`zen-section-heading${compact ? " zen-section-heading--compact" : ""}${className ? ` ${className}` : ""}`}
    >
      <span className="zen-section-heading-title">
        {mark && <span className="zen-section-heading-mark">{mark}</span>}
        <span>{title}</span>
      </span>
      {actions ?? (meta !== undefined && <span className="zen-mono-meta">{meta}</span>)}
    </div>
  );
}

export type MonoTone =
  | "muted"
  | "secondary"
  | "primary"
  | "accent"
  | "warn"
  | "error"
  | "ok"
  | "info";

export interface MonoMetaProps {
  tone?: MonoTone;
  children: ReactNode;
  title?: string;
  className?: string;
}

export function MonoMeta({
  tone = "muted",
  children,
  title,
  className = "",
}: MonoMetaProps) {
  const toneClass = tone === "muted" ? "" : ` zen-mono-meta--${tone}`;
  return (
    <span className={`zen-mono-meta${toneClass}${className ? ` ${className}` : ""}`} title={title}>
      {children}
    </span>
  );
}

export interface KbdProps {
  framed?: boolean;
  children: ReactNode;
  className?: string;
}

export function Kbd({ framed = false, children, className = "" }: KbdProps) {
  return (
    <kbd className={`zen-kbd${framed ? " zen-kbd--framed" : ""}${className ? ` ${className}` : ""}`}>
      {children}
    </kbd>
  );
}

export interface LinkArrowProps {
  href?: string;
  onClick?: () => void;
  children: ReactNode;
  className?: string;
}

export function LinkArrow({ href, onClick, children, className = "" }: LinkArrowProps) {
  const inner = (
    <>
      <span>{children}</span>
      <span className="zen-link-arrow-glyph" aria-hidden="true">
        <IconExternal size={13} />
      </span>
    </>
  );

  if (href) {
    return (
      <a
        href={href}
        onClick={onClick}
        className={`zen-link-arrow${className ? ` ${className}` : ""}`}
      >
        {inner}
      </a>
    );
  }

  return (
    <button
      type="button"
      onClick={onClick}
      className={`zen-link-arrow${className ? ` ${className}` : ""}`}
    >
      {inner}
    </button>
  );
}
