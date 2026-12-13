import { useEffect, useState } from "react";
import { t } from "@/i18n";
import { ping, type Pong } from "@/lib/commands";
import { CommandError } from "@/lib/ipc";

type PingState =
  | { status: "loading" }
  | { status: "ready"; pong: Pong }
  | { status: "error"; error: CommandError };

/** A placeholder page until the shell (LCH-04): it shows that the backend answers. */
export function App() {
  const [state, setState] = useState<PingState>({ status: "loading" });

  useEffect(() => {
    let active = true;
    ping().then(
      (pong) => {
        if (active) setState({ status: "ready", pong });
      },
      (error: unknown) => {
        if (!active) return;
        setState({
          status: "error",
          error:
            error instanceof CommandError
              ? error
              : new CommandError({ kind: "internal", message: String(error) }),
        });
      },
    );
    return () => {
      active = false;
    };
  }, []);

  return (
    <main className="flex min-h-dvh flex-col items-center justify-center gap-6 bg-white p-8 text-zinc-900 dark:bg-zinc-950 dark:text-zinc-100">
      <h1 className="text-4xl font-semibold tracking-tight">{t("app.name")}</h1>
      <p className="text-zinc-600 dark:text-zinc-400">{t("placeholder.tagline")}</p>
      <section aria-labelledby="backend-heading" className="text-sm">
        <h2 id="backend-heading" className="sr-only">
          {t("placeholder.backend")}
        </h2>
        <p role="status" className="text-zinc-700 dark:text-zinc-300">
          {state.status === "loading" && t("placeholder.pinging")}
          {state.status === "ready" && t("placeholder.pong", { version: state.pong.version })}
        </p>
        {state.status === "error" && (
          <p role="alert" className="text-red-700 dark:text-red-400">
            {t("placeholder.error", { message: state.error.message })}
          </p>
        )}
      </section>
    </main>
  );
}
