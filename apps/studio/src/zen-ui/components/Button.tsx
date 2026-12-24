import type { ButtonHTMLAttributes, ReactNode } from "react";

export type ButtonVariant = "ink" | "ghost" | "subtle" | "danger";
export type ButtonSize = "xs" | "sm" | "md" | "lg";

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
  children?: ReactNode;
}

export function Button({
  variant = "ghost",
  size = "md",
  type = "button",
  className = "",
  children,
  ...props
}: ButtonProps) {
  return (
    <button
      type={type}
      className={`zen-btn zen-btn--${variant} zen-btn--${size}${className ? ` ${className}` : ""}`}
      {...props}
    >
      {children}
    </button>
  );
}

export type IconButtonSize = "xs" | "sm" | "md";

export interface IconButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  size?: IconButtonSize;
  active?: boolean;
  indicator?: boolean;
  children?: ReactNode;
}

export function IconButton({
  size = "md",
  active = false,
  indicator = false,
  type = "button",
  className = "",
  children,
  ...props
}: IconButtonProps) {
  const classes = [
    "zen-icon-btn",
    `zen-icon-btn--${size}`,
    active ? "is-active" : "",
    indicator ? "is-indicator" : "",
    className,
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <button type={type} className={classes} {...props}>
      {children}
    </button>
  );
}
