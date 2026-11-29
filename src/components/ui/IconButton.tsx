import type { ButtonHTMLAttributes, ReactNode } from "react";

type IconButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & {
  label: string;
  children: ReactNode;
};

export function IconButton({ label, children, className = "", ...props }: IconButtonProps) {
  return (
    <button
      type="button"
      aria-label={label}
      className={`rounded-md border border-border bg-elevated p-2 text-foreground transition duration-150 hover:border-primary ${className}`}
      {...props}
    >
      {children}
    </button>
  );
}
