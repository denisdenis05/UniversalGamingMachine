import {
  FocusContext,
  useFocusable,
} from "@noriginmedia/norigin-spatial-navigation";
import type { ReactNode } from "react";
/** Keep directional controller navigation inside the active modal. */
export function DialogSurface({ children }: { children: ReactNode }) {
  const { ref, focusKey } = useFocusable({
    focusKey: "error-dialog",
    isFocusBoundary: true,
  });
  return (
    <FocusContext.Provider value={focusKey}>
      <div
        ref={ref}
        className="dialog"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="error-title"
        aria-describedby="error-description"
      >
        {children}
      </div>
    </FocusContext.Provider>
  );
}
