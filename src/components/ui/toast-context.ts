import { createContext, use } from "react";

/** How long a toast stays. Hovering or focusing the toasts pauses it. */
export const TOAST_DURATION_MS = 5000;

export type ToastTone = "info" | "success" | "danger";

export interface ToastOptions {
  title: string;
  description?: string;
  tone?: ToastTone;
}

export interface ToastContextValue {
  /** Shows a result that needs no action: "0.1.0 installed". Errors go inline, where the action was made. */
  toast: (options: ToastOptions) => void;
}

export const ToastContext = createContext<ToastContextValue | null>(null);

export function useToast(): ToastContextValue {
  const value = use(ToastContext);
  if (!value) throw new Error("useToast must be used inside <ToastProvider>.");
  return value;
}
