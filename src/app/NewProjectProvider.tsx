import { useMemo, useState, type ReactNode } from "react";
import { NewProjectDialog } from "@/features/projects/NewProjectDialog";
import { NewProjectContext } from "./new-project-context";
import { useShortcuts } from "./useShortcuts";

/** Holds the New project dialog, which Cmd/Ctrl+N opens from any screen. */
export function NewProjectProvider({ children }: { children: ReactNode }) {
  const [open, setOpen] = useState(false);
  const [template, setTemplate] = useState<string | undefined>(undefined);
  // A new key per opening starts the dialog fresh.
  const [session, setSession] = useState(0);
  const value = useMemo(
    () => ({
      openNewProject: (options?: { template?: string }) => {
        setTemplate(options?.template);
        setSession((n) => n + 1);
        setOpen(true);
      },
    }),
    [],
  );
  useShortcuts([
    {
      keys: "mod+n",
      run: () => {
        value.openNewProject();
      },
    },
  ]);

  return (
    <NewProjectContext value={value}>
      {children}
      {open && (
        <NewProjectDialog
          key={session}
          template={template}
          onClose={() => {
            setOpen(false);
          }}
        />
      )}
    </NewProjectContext>
  );
}
