import { Component, type ErrorInfo, type ReactNode } from "react";
import { Button } from "@/components/ui/Button";
import { t } from "@/i18n";

interface State {
  error: Error | null;
  componentStack: string;
  copied: boolean;
}

/** Shows a friendly error with Reload and Copy details instead of a white window. */
export class ErrorBoundary extends Component<{ children: ReactNode }, State> {
  override state: State = { error: null, componentStack: "", copied: false };

  static getDerivedStateFromError(error: unknown): Partial<State> {
    return { error: error instanceof Error ? error : new Error(String(error)) };
  }

  override componentDidCatch(error: unknown, info: ErrorInfo) {
    this.setState({ componentStack: info.componentStack ?? "" });
    console.error("Unhandled error in the interface.", error);
  }

  details(): string {
    const { error, componentStack } = this.state;
    return [
      `${error?.name ?? "Error"}: ${error?.message ?? ""}`,
      error?.stack ?? "",
      componentStack.trim() ? `Components:${componentStack}` : "",
      `User agent: ${navigator.userAgent}`,
    ]
      .filter(Boolean)
      .join("\n\n");
  }

  copy = () => {
    void navigator.clipboard.writeText(this.details()).then(() => {
      this.setState({ copied: true });
    });
  };

  override render() {
    const { error, copied } = this.state;
    if (!error) return this.props.children;
    return (
      <div
        role="alert"
        className="flex h-dvh flex-col items-center justify-center gap-6 bg-bg p-8 text-text"
      >
        <div className="flex max-w-md flex-col gap-2 text-center">
          <h1 className="text-lg font-semibold">{t("error.title")}</h1>
          <p className="text-muted">{t("error.description")}</p>
        </div>
        <pre
          data-selectable
          className="max-h-40 w-full max-w-xl overflow-auto rounded-control border border-border bg-surface p-3 font-mono text-xs text-muted"
        >
          {error.message}
        </pre>
        <div className="flex gap-2">
          <Button onClick={this.copy}>{copied ? t("error.copied") : t("error.copy")}</Button>
          <Button
            variant="primary"
            onClick={() => {
              window.location.reload();
            }}
          >
            {t("error.reload")}
          </Button>
        </div>
      </div>
    );
  }
}
