import {
  type AnchorHTMLAttributes,
  type ButtonHTMLAttributes,

  type HTMLAttributes,
  type InputHTMLAttributes,
  type ReactNode,
  type SelectHTMLAttributes,
  type TextareaHTMLAttributes,
  useId
} from "react";
import { RiCloseLine, type RemixiconComponentType } from "@remixicon/react";

type Icon = RemixiconComponentType;
type ControlSize = "xs" | "sm" | "md" | "lg" | "small" | "medium" | "large";
type ButtonStyle = {
  variant?: "primary" | "secondary" | "tertiary" | "ghost" | "danger";
  size?: ControlSize;
  leadingIcon?: Icon;
  trailingIcon?: Icon;
  iconOnly?: boolean;
};

export function cx(...values: Array<string | false | null | undefined>) {
  return values.filter(Boolean).join(" ");
}

export function Button({
  variant = "secondary", size = "medium", leadingIcon: Leading, trailingIcon: Trailing,
  iconOnly, className, type = "button", children, ...props
}: Omit<ButtonHTMLAttributes<HTMLButtonElement>, "size"> & ButtonStyle) {
  return (
    <button {...props} type={type} className={cx("nd-button", className)} data-variant={variant}
      data-size={size} data-icon-only={iconOnly || undefined}>
      {Leading && <Leading aria-hidden />}
      {children}
      {Trailing && <Trailing aria-hidden />}
    </button>
  );
}

export function ButtonLink({
  variant = "secondary", size = "medium", leadingIcon: Leading, trailingIcon: Trailing,
  iconOnly, className, children, ...props
}: AnchorHTMLAttributes<HTMLAnchorElement> & ButtonStyle) {
  return (
    <a {...props} className={cx("nd-button", className)} data-variant={variant}
      data-size={size} data-icon-only={iconOnly || undefined}>
      {Leading && <Leading aria-hidden />}
      {children}
      {Trailing && <Trailing aria-hidden />}
    </a>
  );
}

export function IconButton({ icon, ...props }: Parameters<typeof Button>[0] & { icon: Icon }) {
  return <Button {...props} leadingIcon={icon} iconOnly />;
}

export function CloseButton(props: Parameters<typeof Button>[0]) {
  return <IconButton variant="ghost" size="small" aria-label="关闭" {...props} icon={RiCloseLine} />;
}

export function Input({
  size = "medium", leadingIcon: Leading, className, onChange, ...props
}: Omit<InputHTMLAttributes<HTMLInputElement>, "size" | "onChange"> & {
  size?: ControlSize; leadingIcon?: Icon; onChange?: (value: string) => void;
}) {
  return (
    <span className={cx("nd-input", className)} data-size={size}>
      {Leading && <Leading aria-hidden />}
      <input {...props} onChange={(event) => onChange?.(event.currentTarget.value)} />
    </span>
  );
}

type TextareaProps = TextareaHTMLAttributes<HTMLTextAreaElement> & {
  fieldClassName?: string; resize?: "none" | "vertical" | "horizontal" | "both";
};

export function TextareaBase({ fieldClassName, className, resize = "vertical", style, ...props }: TextareaProps) {
  return <textarea {...props} style={{ resize, ...style }} className={cx("nd-textarea", className, fieldClassName)} />;
}

export function Textarea({ onChange, ...props }: Omit<TextareaProps, "onChange"> & { onChange?: (value: string) => void }) {
  return <TextareaBase {...props} onChange={(event) => onChange?.(event.currentTarget.value)} />;
}

export function Select({
  selectedKey, onSelectionChange, isDisabled, size = "medium", className, placeholder, children, ...props
}: Omit<SelectHTMLAttributes<HTMLSelectElement>, "size" | "onChange" | "value"> & {
  selectedKey?: string | null; onSelectionChange?: (value: string) => void;
  isDisabled?: boolean; size?: ControlSize; placeholder?: string;
}) {
  return (
    <select {...props} data-size={size} className={cx("nd-select", className)}
      disabled={isDisabled || props.disabled} value={selectedKey ?? ""}
      onChange={(event) => onSelectionChange?.(event.currentTarget.value)}>
      {(placeholder || !selectedKey) && <option value="" disabled>{placeholder ?? "请选择"}</option>}
      {children}
    </select>
  );
}

export function SelectItem({ id, children }: { id: string; children: ReactNode }) {
  return <option value={id}>{children}</option>;
}

interface SegmentItemProps {
  id: string;
  children: ReactNode;
  className?: string;
}

export function SegmentedControlItem(_props: SegmentItemProps) {
  return null;
}

export function SegmentedControl({
  children, className, selectedKeys, onSelectionChange, isDisabled, ...props
}: Omit<HTMLAttributes<HTMLDivElement>, "onChange" | "children"> & {
  children: React.ReactElement<SegmentItemProps> | React.ReactElement<SegmentItemProps>[];
  selectedKeys: Iterable<string>; onSelectionChange: (keys: Set<string>) => void; isDisabled?: boolean;
}) {
  const name = useId();
  const selected = Array.from(selectedKeys)[0];
  return (
    <div {...props} className={cx("nd-segments", className)} role="radiogroup">
      {[children].flat().map(({ props: item }) => (
        <label className={item.className} key={item.id}>
          <input type="radio" name={name} value={item.id} disabled={isDisabled} checked={selected === item.id}
            onChange={() => onSelectionChange(new Set([item.id]))} />
          <span>{item.children}</span>
        </label>
      ))}
    </div>
  );
}

export function Switch({
  isSelected, onChange, size, className, isDisabled, ...props
}: Omit<InputHTMLAttributes<HTMLInputElement>, "size" | "onChange" | "type"> & {
  isSelected: boolean; onChange: (checked: boolean) => void; size?: ControlSize; isDisabled?: boolean;
}) {
  return (
    <input {...props} className={cx("nd-switch", className)} data-size={size}
      type="checkbox" role="switch" disabled={isDisabled || props.disabled} checked={isSelected}
      onChange={(event) => onChange(event.currentTarget.checked)} />
  );
}

export type ChipColor = "neutral" | "blue" | "lime" | "pink" | "rose" | "orange" | "yellow" | "primary";
interface BadgeProps extends HTMLAttributes<HTMLSpanElement> {
  color?: ChipColor;
  variant?: "caption";
}

export function Chip({ color = "neutral", variant, className, ...props }: BadgeProps) {
  return <span {...props} className={cx("nd-chip", className)} data-color={color} data-variant={variant} />;
}

export function Counter(props: BadgeProps) {
  return <Chip {...props} className={cx("nd-counter", props.className)} />;
}

export function Avatar({ initials, color, size, className }: {
  initials: string; color?: ChipColor; size?: ControlSize; className?: string;
}) {
  return <span aria-hidden className={cx("nd-avatar", className)} data-size={size} data-color={color}>{initials}</span>;
}
