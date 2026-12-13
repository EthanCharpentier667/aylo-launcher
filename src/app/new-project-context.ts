import { createContext, use } from "react";

export interface NewProjectContextValue {
  /** Opens the New project dialog, with `template` chosen first when the engine has it. */
  openNewProject: (options?: { template?: string }) => void;
}

export const NewProjectContext = createContext<NewProjectContextValue | null>(null);

export function useNewProject(): NewProjectContextValue {
  const value = use(NewProjectContext);
  if (!value) throw new Error("useNewProject must be used inside <NewProjectProvider>.");
  return value;
}
