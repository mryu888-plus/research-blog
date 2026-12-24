import {
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
  type InputHTMLAttributes,
  type ReactNode,
  type Ref,
  type TextareaHTMLAttributes,
} from "react";
import { createPortal } from "react-dom";
import { IconCheck, IconChevronDown, IconClose, IconSearch } from "../icons";
import { MonoMeta } from "./Typography";

export interface FieldProps {
  label: string;
  htmlFor?: string;
  hint?: string;
  error?: string | null;
  children: ReactNode;
  className?: string;
}

export function Field({
  label,
  htmlFor,
  hint,
  error,
  children,
  className = "",
}: FieldProps) {
  return (
    <div className={`zen-field${className ? ` ${className}` : ""}`}>
      <div className="zen-field-head">
        <label className="zen-field-label" htmlFor={htmlFor}>
          {label}
        </label>
        {hint && <span className="zen-field-hint">{hint}</span>}
      </div>
      {children}
      {error && (
        <div className="zen-field-error" role="alert">
          {error}
        </div>
      )}
    </div>
  );
}

export interface InputProps extends InputHTMLAttributes<HTMLInputElement> {
  inputSize?: "sm" | "md";
  mono?: boolean;
  invalid?: boolean;
  ref?: Ref<HTMLInputElement>;
}

export function Input({
  inputSize = "md",
  mono = false,
  invalid = false,
  className = "",
  ref,
  ...props
}: InputProps) {
  const classes = [
    "zen-input",
    inputSize === "sm" ? "zen-input--sm" : "",
    mono ? "zen-input--mono" : "",
    className,
  ]
    .filter(Boolean)
    .join(" ");

  return <input ref={ref} className={classes} aria-invalid={invalid || undefined} {...props} />;
}

export interface TextareaProps extends TextareaHTMLAttributes<HTMLTextAreaElement> {
  mono?: boolean;
  invalid?: boolean;
  ref?: Ref<HTMLTextAreaElement>;
}

export function Textarea({
  mono = false,
  invalid = false,
  className = "",
  ref,
  ...props
}: TextareaProps) {
  const classes = ["zen-textarea", mono ? "zen-textarea--mono" : "", className]
    .filter(Boolean)
    .join(" ");
  return <textarea ref={ref} className={classes} aria-invalid={invalid || undefined} {...props} />;
}

export interface SearchInputProps {
  value: string;
  onValueChange: (value: string) => void;
  placeholder?: string;
  inputSize?: "sm" | "md";
  ariaLabel?: string;
  className?: string;
}

export function SearchInput({
  value,
  onValueChange,
  placeholder = "筛选…",
  inputSize = "sm",
  ariaLabel = "搜索",
  className = "",
}: SearchInputProps) {
  const inputRef = useRef<HTMLInputElement | null>(null);
  return (
    <div className={`zen-search${value ? " has-value" : ""}${className ? ` ${className}` : ""}`}>
      <span className="zen-search-icon" aria-hidden="true">
        <IconSearch size={13} />
      </span>
      <Input
        ref={inputRef}
        type="text"
        inputSize={inputSize}
        value={value}
        onChange={(e) => onValueChange(e.target.value)}
        placeholder={placeholder}
        aria-label={ariaLabel}
      />
      {value && (
        <button
          type="button"
          className="zen-search-clear"
          aria-label="清空搜索"
          onClick={() => {
            onValueChange("");
            inputRef.current?.focus();
          }}
        >
          <IconClose size={12} />
        </button>
      )}
    </div>
  );
}

export interface SelectOption<T extends string = string> {
  value: T;
  label: string;
  meta?: string;
  disabled?: boolean;
}

export interface SelectProps<T extends string = string> {
  id?: string;
  value: T;
  options: readonly SelectOption<T>[];
  onChange: (value: T) => void;
  placeholder?: string;
  size?: "sm" | "md";
  disabled?: boolean;
  ariaLabel?: string;
  className?: string;
}

export function Select<T extends string = string>({
  id,
  value,
  options,
  onChange,
  placeholder = "请选择",
  size = "md",
  disabled = false,
  ariaLabel,
  className = "",
}: SelectProps<T>) {
  const listboxId = useId();
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const popoverRef = useRef<HTMLDivElement | null>(null);
  const [open, setOpen] = useState(false);
  const [highlightedIndex, setHighlightedIndex] = useState(-1);
  const [coords, setCoords] = useState<{ top: number; left: number; width: number }>({
    top: 0,
    left: 0,
    width: 200,
  });

  const selected = options.find((opt) => opt.value === value);

  const updatePosition = () => {
    const trigger = triggerRef.current;
    if (!trigger) return;
    const rect = trigger.getBoundingClientRect();
    const estimatedHeight = Math.min(268, options.length * 36 + 10);
    const spaceBelow = window.innerHeight - rect.bottom - 10;
    const openUp = spaceBelow < estimatedHeight && rect.top > estimatedHeight + 10;
    setCoords({
      top: openUp ? Math.max(8, rect.top - estimatedHeight - 4) : rect.bottom + 4,
      left: Math.max(8, Math.min(rect.left, window.innerWidth - rect.width - 8)),
      width: rect.width,
    });
  };

  useLayoutEffect(() => {
    if (!open) return;
    updatePosition();
    const idx = options.findIndex((o) => o.value === value && !o.disabled);
    setHighlightedIndex(idx >= 0 ? idx : options.findIndex((o) => !o.disabled));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, options, value]);

  useEffect(() => {
    if (!open) return;
    const onPointerDown = (event: MouseEvent) => {
      const target = event.target as Node;
      if (triggerRef.current?.contains(target) || popoverRef.current?.contains(target)) {
        return;
      }
      setOpen(false);
    };
    const onScrollOrResize = () => updatePosition();
    window.addEventListener("mousedown", onPointerDown);
    window.addEventListener("resize", onScrollOrResize);
    window.addEventListener("scroll", onScrollOrResize, true);
    return () => {
      window.removeEventListener("mousedown", onPointerDown);
      window.removeEventListener("resize", onScrollOrResize);
      window.removeEventListener("scroll", onScrollOrResize, true);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);

  const moveHighlight = (delta: number) => {
    if (!options.length) return;
    let next = highlightedIndex;
    for (let i = 0; i < options.length; i++) {
      next = (next + delta + options.length) % options.length;
      if (!options[next].disabled) {
        setHighlightedIndex(next);
        return;
      }
    }
  };

  const commit = (option: SelectOption<T> | undefined) => {
    if (!option || option.disabled) return;
    onChange(option.value);
    setOpen(false);
    triggerRef.current?.focus();
  };

  return (
    <>
      <button
        ref={triggerRef}
        id={id}
        type="button"
        role="combobox"
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={listboxId}
        aria-label={ariaLabel}
        disabled={disabled}
        className={`zen-select-trigger${size === "sm" ? " zen-select-trigger--sm" : ""}${className ? ` ${className}` : ""}`}
        onClick={() => setOpen((v) => !v)}
        onKeyDown={(e) => {
          if (e.key === "ArrowDown") {
            e.preventDefault();
            if (!open) {
              setOpen(true);
            } else {
              moveHighlight(1);
            }
          } else if (e.key === "ArrowUp") {
            e.preventDefault();
            if (!open) {
              setOpen(true);
            } else {
              moveHighlight(-1);
            }
          } else if (e.key === "Home" && open) {
            e.preventDefault();
            const first = options.findIndex((o) => !o.disabled);
            if (first >= 0) setHighlightedIndex(first);
          } else if (e.key === "End" && open) {
            e.preventDefault();
            for (let i = options.length - 1; i >= 0; i--) {
              if (!options[i].disabled) {
                setHighlightedIndex(i);
                break;
              }
            }
          } else if ((e.key === "Enter" || e.key === " ") && open) {
            e.preventDefault();
            commit(options[highlightedIndex]);
          } else if (e.key === "Escape" && open) {
            e.preventDefault();
            e.stopPropagation();
            setOpen(false);
          }
        }}
      >
        <span className={`zen-select-value${selected ? "" : " is-placeholder"}`}>
          {selected ? selected.label : placeholder}
        </span>
        <span className="zen-select-chevron" aria-hidden="true">
          <IconChevronDown size={14} />
        </span>
      </button>

      {open &&
        createPortal(
          <div
            ref={popoverRef}
            id={listboxId}
            role="listbox"
            className="zen-popover-surface zen-select-list"
            style={{
              position: "fixed",
              top: coords.top,
              left: coords.left,
              width: coords.width,
            }}
          >
            {options.map((opt, idx) => {
              const isSelected = opt.value === value;
              const isHighlighted = idx === highlightedIndex;
              return (
                <button
                  key={opt.value || "__empty__"}
                  type="button"
                  role="option"
                  aria-selected={isSelected}
                  disabled={opt.disabled}
                  className={`zen-select-option${isSelected ? " is-selected" : ""}${isHighlighted ? " is-highlighted" : ""}`}
                  onMouseEnter={() => setHighlightedIndex(idx)}
                  onClick={() => commit(opt)}
                >
                  <span className="zen-select-option-label">{opt.label}</span>
                  <span className="zen-select-option-right">
                    {opt.meta && <MonoMeta>{opt.meta}</MonoMeta>}
                    {isSelected && (
                      <span className="zen-select-check" aria-hidden="true">
                        <IconCheck size={13} />
                      </span>
                    )}
                  </span>
                </button>
              );
            })}
          </div>,
          document.body
        )}
    </>
  );
}

export interface SwitchProps {
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
  label?: ReactNode;
  disabled?: boolean;
  id?: string;
}

export function Switch({ checked, onCheckedChange, label, disabled = false, id }: SwitchProps) {
  const autoId = useId();
  const switchId = id ?? autoId;
  return (
    <label
      htmlFor={switchId}
      className={`zen-switch-row${disabled ? " is-disabled" : ""}`}
    >
      <button
        id={switchId}
        type="button"
        role="switch"
        aria-checked={checked}
        disabled={disabled}
        className="zen-switch"
        onClick={() => onCheckedChange(!checked)}
      >
        <span className="zen-switch-thumb" />
      </button>
      {label && <span>{label}</span>}
    </label>
  );
}

export interface SegmentedOption<T extends string = string> {
  value: T;
  label: ReactNode;
  disabled?: boolean;
}

export interface SegmentedControlProps<T extends string = string> {
  value: T;
  options: readonly SegmentedOption<T>[];
  onChange: (value: T) => void;
  size?: "sm" | "md";
  ariaLabel?: string;
  className?: string;
}

export function SegmentedControl<T extends string = string>({
  value,
  options,
  onChange,
  size = "sm",
  ariaLabel,
  className = "",
}: SegmentedControlProps<T>) {
  return (
    <div
      role="radiogroup"
      aria-label={ariaLabel}
      className={`zen-segmented${size === "md" ? " zen-segmented--md" : ""}${className ? ` ${className}` : ""}`}
    >
      {options.map((opt) => {
        const active = opt.value === value;
        return (
          <button
            key={opt.value}
            type="button"
            role="radio"
            aria-checked={active}
            disabled={opt.disabled}
            className={`zen-segmented-item${active ? " is-active" : ""}`}
            onClick={() => onChange(opt.value)}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}
