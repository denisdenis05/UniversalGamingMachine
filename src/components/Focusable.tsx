import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import type { ReactNode } from "react";
export function Focusable({
  id,
  onActivate,
  children,
  className = "",
  role,
  selected,
  disabled = false,
}: {
  id: string;
  onActivate: () => void;
  children: ReactNode;
  className?: string;
  role?: string;
  selected?: boolean;
  disabled?: boolean;
}) {
  const { ref, focused, focusSelf } = useFocusable({
    focusKey: id,
    onEnterPress: () => {
      if (!disabled) onActivate();
    },
    focusable: !disabled,
  });
  return (
    <button
      ref={ref}
      data-focus-key={id}
      role={role}
      aria-selected={role === "tab" ? selected : undefined}
      aria-disabled={disabled}
      tabIndex={-1}
      className={`${className} ${focused ? "is-focused" : ""}`}
      onMouseEnter={() => !disabled && focusSelf()}
      onClick={() => !disabled && onActivate()}
    >
      {children}
    </button>
  );
}
