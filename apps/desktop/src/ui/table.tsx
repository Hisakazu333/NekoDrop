import type { HTMLAttributes, ReactNode } from "react";

export function Table({ size, ...props }: HTMLAttributes<HTMLTableElement> & { size?: string }) {
  return <table {...props} className="nd-table" data-size={size} />;
}

export function TableHeader({ children }: { children: ReactNode }) {
  return <thead><tr>{children}</tr></thead>;
}

export function TableColumn({ children }: { children: ReactNode }) {
  return <th scope="col">{children}</th>;
}

export function TableBody<T>({ items, children }: { items: T[]; children: (item: T) => ReactNode }) {
  return <tbody>{items.map(children)}</tbody>;
}

export function TableRow(props: HTMLAttributes<HTMLTableRowElement>) {
  return <tr {...props} />;
}

export function TableCell(props: HTMLAttributes<HTMLTableCellElement>) {
  return <td {...props} />;
}
