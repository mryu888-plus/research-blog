import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type FormEvent,
  type MouseEvent as ReactMouseEvent,
  type ReactNode,
} from "react";
import { createPortal } from "react-dom";
import { IconClose, IconSearch } from "../icons";
import { Button, IconButton } from "./Button";
import { StatusDot } from "./Feedback";
import { Kbd, MonoMeta } from "./Typography";

export interface DialogProps {
  open: boolean;
  onClose: () => void;
  title?: ReactNode;
  description?: ReactNode;
  size?: "sm" | "md" | "lg";
  footer?: ReactNode;
  closeOnBackdrop?: boolean;
  closeOnEscape?: boolean;
  showCloseButton?: boolean;
  asForm?: boolean;
  onSubmit?: (event: FormEvent<HTMLFormElement>) => void;
  children?: ReactNode;
  className?: string;
}

export function Dialog({
  open,
  onClose,
  title,
  description,
  size = "md",
  footer,
  closeOnBackdrop = true,
  closeOnEscape = true,
  showCloseButton = false,
  asForm = false,
  onSubmit,
  children,
  className = "",
}: DialogProps) {
  const prevFocusRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    if (!open) return;
    prevFocusRef.current = document.activeElement as HTMLElement | null;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && closeOnEscape) {
        event.preventDefault();
        onClose();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      prevFocusRef.current?.focus?.();
    };
  }, [open, closeOnEscape, onClose]);

  if (!open) return null;

  const sizeClass = size === "md" ? "" : ` zen-dialog--${size}`;
  const panelClass = `zen-dialog${sizeClass}${className ? ` ${className}` : ""}`;

  const body = (
    <>
      {(title || description || showCloseButton) && (
        <div className="zen-dialog-header">
          <div>
            {title && <h2 className="zen-dialog-title">{title}</h2>}
            {description && <p className="zen-dialog-desc">{description}</p>}
          </div>
          {showCloseButton && (
            <IconButton size="xs" onClick={onClose} aria-label="关闭对话框" title="关闭">
              <IconClose size={14} />
            </IconButton>
          )}
        </div>
      )}
      {children}
      {footer && <div className="zen-dialog-footer">{footer}</div>}
    </>
  );

  return createPortal(
    <div
      className="zen-backdrop"
      role="dialog"
      aria-modal="true"
      onClick={(e) => {
        if (closeOnBackdrop && e.target === e.currentTarget) onClose();
      }}
    >
      {asForm ? (
        <form className={panelClass} onSubmit={onSubmit}>
          {body}
        </form>
      ) : (
        <div className={panelClass}>{body}</div>
      )}
    </div>,
    document.body
  );
}

export interface ConfirmDialogProps {
  open: boolean;
  title: string;
  description?: ReactNode;
  confirmLabel?: string;
  cancelLabel?: string;
  danger?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmDialog({
  open,
  title,
  description,
  confirmLabel = "确认",
  cancelLabel = "取消",
  danger = false,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  return (
    <Dialog
      open={open}
      onClose={onCancel}
      title={title}
      description={description}
      size="sm"
      footer={
        <>
          <Button variant="ghost" onClick={onCancel}>
            {cancelLabel}
          </Button>
          <Button variant={danger ? "danger" : "ink"} onClick={onConfirm}>
            {confirmLabel}
          </Button>
        </>
      }
    />
  );
}

export interface CommandPaletteItem {
  id: string;
  title: string;
  subtitle?: string;
  group?: string;
  draft?: boolean;
  shortcut?: string;
  icon?: ReactNode;
  keywords?: string[];
}

export interface CommandPaletteProps {
  open: boolean;
  onClose: () => void;
  items: readonly CommandPaletteItem[];
  onSelect: (id: string) => void;
  placeholder?: string;
  emptyText?: string;
  ariaLabel?: string;
}

export function CommandPalette({
  open,
  onClose,
  items,
  onSelect,
  placeholder = "输入标题、命令或路径…",
  emptyText = "没有匹配的项目",
  ariaLabel = "命令面板",
}: CommandPaletteProps) {
  const [query, setQuery] = useState("");
  const [selectedIndex, setSelectedIndex] = useState(0);
  const inputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    if (open) {
      setQuery("");
      setSelectedIndex(0);
      setTimeout(() => inputRef.current?.focus(), 0);
    }
  }, [open]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return items;
    return items.filter(
      (item) =>
        item.title.toLowerCase().includes(q) ||
        (item.subtitle?.toLowerCase().includes(q) ?? false) ||
        item.id.toLowerCase().includes(q) ||
        (item.keywords?.some((kw) => kw.toLowerCase().includes(q)) ?? false)
    );
  }, [items, query]);

  useEffect(() => {
    setSelectedIndex(0);
  }, [query]);

  if (!open) return null;

  const choose = (index: number) => {
    const target = filtered[index];
    if (!target) return;
    onSelect(target.id);
    onClose();
  };

  let lastGroup: string | undefined;

  return createPortal(
    <div
      className="zen-backdrop zen-backdrop--top"
      role="dialog"
      aria-modal="true"
      aria-label={ariaLabel}
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="zen-palette">
        <div className="zen-palette-input-wrap">
          <IconSearch size={16} />
          <input
            ref={inputRef}
            className="zen-palette-input"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={placeholder}
            onKeyDown={(e) => {
              if (e.key === "Escape") {
                e.preventDefault();
                onClose();
              } else if (e.key === "ArrowDown") {
                e.preventDefault();
                setSelectedIndex((i) => Math.min(i + 1, Math.max(0, filtered.length - 1)));
              } else if (e.key === "ArrowUp") {
                e.preventDefault();
                setSelectedIndex((i) => Math.max(0, i - 1));
              } else if (e.key === "Enter") {
                e.preventDefault();
                choose(selectedIndex);
              }
            }}
          />
        </div>
        <div className="zen-palette-list" role="listbox">
          {filtered.length === 0 ? (
            <div className="zen-inspector-empty" style={{ padding: 14 }}>
              {emptyText}
            </div>
          ) : (
            filtered.map((item, idx) => {
              const showGroup = Boolean(item.group && item.group !== lastGroup);
              if (item.group) lastGroup = item.group;
              return (
                <div key={item.id}>
                  {showGroup && <div className="zen-palette-group">{item.group}</div>}
                  <button
                    type="button"
                    role="option"
                    aria-selected={idx === selectedIndex}
                    className={`zen-palette-item${idx === selectedIndex ? " is-active" : ""}`}
                    onMouseEnter={() => setSelectedIndex(idx)}
                    onClick={() => choose(idx)}
                  >
                    <span className="zen-palette-item-main">
                      {item.draft && <StatusDot tone="draft" title="草稿" />}
                      {item.icon}
                      <span className="zen-palette-item-title">{item.title}</span>
                    </span>
                    <span style={{ display: "inline-flex", alignItems: "center", gap: 10, flexShrink: 0 }}>
                      {item.subtitle && <MonoMeta>{item.subtitle}</MonoMeta>}
                      {item.shortcut && <Kbd framed>{item.shortcut}</Kbd>}
                    </span>
                  </button>
                </div>
              );
            })
          )}
        </div>
        <div className="zen-palette-footer">
          <div className="zen-palette-hints">
            <span>
              <Kbd>↑↓</Kbd> 选择
            </span>
            <span>
              <Kbd>Enter</Kbd> 打开
            </span>
            <span>
              <Kbd>Esc</Kbd> 关闭
            </span>
          </div>
          <MonoMeta>{filtered.length} 项</MonoMeta>
        </div>
      </div>
    </div>,
    document.body
  );
}

export interface DropdownMenuItem {
  id: string;
  label: string;
  icon?: ReactNode;
  shortcut?: string;
  danger?: boolean;
  disabled?: boolean;
  separatorBefore?: boolean;
  onSelect: () => void;
}

export type ContextMenuItem = DropdownMenuItem;

function MenuItemsList({
  items,
  header,
  activeIndex,
  onHoverIndex,
  onSelect,
}: {
  items: readonly DropdownMenuItem[];
  header?: string;
  activeIndex: number;
  onHoverIndex: (index: number) => void;
  onSelect: (item: DropdownMenuItem) => void;
}) {
  const hasAnyIcon = items.some((item) => item.icon !== undefined);
  return (
    <>
      {header && <div className="zen-menu-header">{header}</div>}
      {items.map((item, index) => (
        <div key={item.id}>
          {item.separatorBefore && <div className="zen-menu-sep" role="separator" />}
          <button
            type="button"
            role="menuitem"
            disabled={item.disabled}
            className={`zen-menu-item${item.danger ? " zen-menu-item--danger" : ""}${activeIndex === index ? " is-active" : ""}`}
            onMouseEnter={() => onHoverIndex(index)}
            onClick={() => onSelect(item)}
          >
            <span className="zen-menu-item-left">
              {hasAnyIcon && (
                <span className="zen-menu-item-icon" aria-hidden="true">
                  {item.icon}
                </span>
              )}
              <span>{item.label}</span>
            </span>
            {item.shortcut && <Kbd>{item.shortcut}</Kbd>}
          </button>
        </div>
      ))}
    </>
  );
}

export interface DropdownMenuProps {
  items: readonly DropdownMenuItem[];
  align?: "start" | "end";
  placement?: "auto" | "top" | "bottom";
  trigger: (props: { open: boolean; toggle: () => void }) => ReactNode;
}

export function DropdownMenu({
  items,
  align = "start",
  placement = "auto",
  trigger,
}: DropdownMenuProps) {
  const anchorRef = useRef<HTMLSpanElement | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const [open, setOpen] = useState(false);
  const [activeIndex, setActiveIndex] = useState(-1);
  const [coords, setCoords] = useState({ top: 0, left: 0 });

  const updatePos = useCallback(() => {
    const el = anchorRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const menuWidth = menuRef.current?.offsetWidth || 200;
    const menuHeight = menuRef.current?.offsetHeight || 160;
    const rawLeft = align === "end" ? rect.right - menuWidth : rect.left;
    const left = Math.max(8, Math.min(rawLeft, window.innerWidth - menuWidth - 8));
    const fitsBelow = rect.bottom + 6 + menuHeight <= window.innerHeight - 8;
    const openAbove = placement === "top" || (placement === "auto" && !fitsBelow);
    const top = openAbove
      ? Math.max(8, rect.top - menuHeight - 6)
      : Math.min(rect.bottom + 6, window.innerHeight - menuHeight - 8);
    setCoords({ top, left });
  }, [align, placement]);

  useLayoutEffect(() => {
    if (open) {
      setActiveIndex(-1);
      updatePos();
    }
  }, [open, updatePos]);

  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      const target = e.target as Node;
      if (anchorRef.current?.contains(target) || menuRef.current?.contains(target)) return;
      setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        setOpen(false);
      } else if (e.key === "ArrowDown") {
        e.preventDefault();
        setActiveIndex((cur) => {
          for (let i = 1; i <= items.length; i++) {
            const next = (cur + i) % items.length;
            if (!items[next].disabled) return next;
          }
          return cur;
        });
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        setActiveIndex((cur) => {
          for (let i = 1; i <= items.length; i++) {
            const next = (cur - i + items.length) % items.length;
            if (!items[next].disabled) return next;
          }
          return cur;
        });
      } else if (e.key === "Enter" && activeIndex >= 0) {
        const chosen = items[activeIndex];
        if (chosen && !chosen.disabled) {
          e.preventDefault();
          setOpen(false);
          chosen.onSelect();
        }
      }
    };
    window.addEventListener("mousedown", onDown);
    window.addEventListener("keydown", onKey);
    window.addEventListener("resize", updatePos);
    return () => {
      window.removeEventListener("mousedown", onDown);
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("resize", updatePos);
    };
  }, [open, items, activeIndex, updatePos]);

  return (
    <>
      <span ref={anchorRef} style={{ display: "inline-flex" }}>
        {trigger({ open, toggle: () => setOpen((v) => !v) })}
      </span>
      {open &&
        createPortal(
          <div
            ref={menuRef}
            role="menu"
            className="zen-popover-surface zen-menu"
            style={{ position: "fixed", top: coords.top, left: coords.left }}
            onContextMenu={(e) => e.preventDefault()}
          >
            <MenuItemsList
              items={items}
              activeIndex={activeIndex}
              onHoverIndex={setActiveIndex}
              onSelect={(item) => {
                setOpen(false);
                item.onSelect();
              }}
            />
          </div>,
          document.body
        )}
    </>
  );
}

interface ContextMenuState {
  x: number;
  y: number;
  header?: string;
  items: readonly ContextMenuItem[];
}

interface ContextMenuApi {
  open: (
    event: ReactMouseEvent | MouseEvent,
    items: readonly ContextMenuItem[],
    options?: { header?: string }
  ) => void;
  close: () => void;
}

const ContextMenuContext = createContext<ContextMenuApi>({
  open: () => {},
  close: () => {},
});

export function useContextMenu(): ContextMenuApi {
  return useContext(ContextMenuContext);
}

export function ContextMenuProvider({ children }: { children: ReactNode }) {
  const [state, setState] = useState<ContextMenuState | null>(null);
  const [coords, setCoords] = useState({ top: 0, left: 0 });
  const [activeIndex, setActiveIndex] = useState(-1);
  const menuRef = useRef<HTMLDivElement | null>(null);

  const close = useCallback(() => setState(null), []);

  const open = useCallback(
    (
      event: ReactMouseEvent | MouseEvent,
      items: readonly ContextMenuItem[],
      options?: { header?: string }
    ) => {
      event.preventDefault();
      event.stopPropagation();
      if (!items.length) {
        setState(null);
        return;
      }
      setActiveIndex(-1);
      setCoords({ top: event.clientY, left: event.clientX });
      setState({
        x: event.clientX,
        y: event.clientY,
        header: options?.header,
        items,
      });
    },
    []
  );

  // Suppress WebView2 native context menu globally; provide a clean ZEN edit menu on plain text inputs.
  useEffect(() => {
    const onGlobalContextMenu = (event: MouseEvent) => {
      if (event.defaultPrevented) return;
      const target = event.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === "INPUT" || target.tagName === "TEXTAREA") &&
        !(target as HTMLInputElement).readOnly &&
        !(target as HTMLInputElement).disabled
      ) {
        const el = target as HTMLInputElement | HTMLTextAreaElement;
        const hasSelection = (el.selectionStart ?? 0) !== (el.selectionEnd ?? 0);
        open(event, [
          {
            id: "input-cut",
            label: "剪切",
            shortcut: "Ctrl X",
            disabled: !hasSelection,
            onSelect: () => {
              el.focus();
              document.execCommand("cut");
            },
          },
          {
            id: "input-copy",
            label: "复制",
            shortcut: "Ctrl C",
            disabled: !hasSelection,
            onSelect: () => {
              el.focus();
              document.execCommand("copy");
            },
          },
          {
            id: "input-paste",
            label: "粘贴",
            shortcut: "Ctrl V",
            onSelect: () => {
              el.focus();
              void navigator.clipboard
                ?.readText()
                .then((text) => {
                  const start = el.selectionStart ?? el.value.length;
                  const end = el.selectionEnd ?? el.value.length;
                  el.setRangeText(text, start, end, "end");
                  el.dispatchEvent(new Event("input", { bubbles: true }));
                })
                .catch(() => {
                  document.execCommand("paste");
                });
            },
          },
          {
            id: "input-select-all",
            label: "全选",
            shortcut: "Ctrl A",
            separatorBefore: true,
            onSelect: () => {
              el.focus();
              el.select();
            },
          },
        ]);
        return;
      }
      event.preventDefault();
      setState(null);
    };
    window.addEventListener("contextmenu", onGlobalContextMenu);
    return () => window.removeEventListener("contextmenu", onGlobalContextMenu);
  }, [open]);

  // Clamp position to viewport once rendered so the menu never clips off-screen.
  useLayoutEffect(() => {
    if (!state || !menuRef.current) return;
    const rect = menuRef.current.getBoundingClientRect();
    const margin = 8;
    const left =
      state.x + rect.width + margin > window.innerWidth
        ? Math.max(margin, state.x - rect.width)
        : Math.max(margin, state.x);
    const top =
      state.y + rect.height + margin > window.innerHeight
        ? Math.max(margin, state.y - rect.height)
        : Math.max(margin, state.y);
    setCoords({ top, left });
  }, [state]);

  useEffect(() => {
    if (!state) return;
    const onDown = (e: MouseEvent) => {
      if (menuRef.current?.contains(e.target as Node)) return;
      setState(null);
    };
    const onKey = (e: KeyboardEvent) => {
      const items = state.items;
      if (e.key === "Escape") {
        e.preventDefault();
        setState(null);
      } else if (e.key === "ArrowDown") {
        e.preventDefault();
        setActiveIndex((cur) => {
          for (let i = 1; i <= items.length; i++) {
            const next = (cur + i) % items.length;
            if (!items[next].disabled) return next;
          }
          return cur;
        });
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        setActiveIndex((cur) => {
          for (let i = 1; i <= items.length; i++) {
            const next = (cur - i + items.length) % items.length;
            if (!items[next].disabled) return next;
          }
          return cur;
        });
      } else if (e.key === "Home") {
        e.preventDefault();
        const first = items.findIndex((i) => !i.disabled);
        if (first >= 0) setActiveIndex(first);
      } else if (e.key === "End") {
        e.preventDefault();
        for (let i = items.length - 1; i >= 0; i--) {
          if (!items[i].disabled) {
            setActiveIndex(i);
            break;
          }
        }
      } else if (e.key === "Enter" && activeIndex >= 0) {
        const chosen = items[activeIndex];
        if (chosen && !chosen.disabled) {
          e.preventDefault();
          setState(null);
          chosen.onSelect();
        }
      }
    };
    const onDismiss = () => setState(null);
    window.addEventListener("mousedown", onDown, true);
    window.addEventListener("keydown", onKey, true);
    window.addEventListener("resize", onDismiss);
    window.addEventListener("blur", onDismiss);
    window.addEventListener("scroll", onDismiss, true);
    return () => {
      window.removeEventListener("mousedown", onDown, true);
      window.removeEventListener("keydown", onKey, true);
      window.removeEventListener("resize", onDismiss);
      window.removeEventListener("blur", onDismiss);
      window.removeEventListener("scroll", onDismiss, true);
    };
  }, [state, activeIndex]);

  const apiValue = useMemo<ContextMenuApi>(() => ({ open, close }), [open, close]);

  return (
    <ContextMenuContext.Provider value={apiValue}>
      {children}
      {state &&
        createPortal(
          <div
            ref={menuRef}
            role="menu"
            className="zen-popover-surface zen-menu zen-context-menu"
            style={{ position: "fixed", top: coords.top, left: coords.left }}
            onContextMenu={(e) => e.preventDefault()}
          >
            <MenuItemsList
              items={state.items}
              header={state.header}
              activeIndex={activeIndex}
              onHoverIndex={setActiveIndex}
              onSelect={(item) => {
                setState(null);
                item.onSelect();
              }}
            />
          </div>,
          document.body
        )}
    </ContextMenuContext.Provider>
  );
}
