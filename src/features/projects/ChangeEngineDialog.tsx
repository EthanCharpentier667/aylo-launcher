import { useEffect, useState } from "react";
import { Button } from "@/components/ui/Button";
import { Dialog } from "@/components/ui/Dialog";
import { Field } from "@/components/ui/Field";
import { Select } from "@/components/ui/Select";
import { t } from "@/i18n";
import { listInstalled } from "@/lib/install";
import { setProjectEngine, type ProjectEntry } from "@/lib/projects";

export interface ChangeEngineDialogProps {
  project: ProjectEntry;
  onClose: () => void;
}

/** Picks the installed engine version a project opens with. */
export function ChangeEngineDialog({ project, onClose }: ChangeEngineDialogProps) {
  const [versions, setVersions] = useState<string[] | null>(null);
  const [value, setValue] = useState(project.engine ?? "");
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    let active = true;
    listInstalled().then(
      (engines) => {
        if (!active) return;
        const list = engines.map((e) => e.version);
        setVersions(list);
        setValue((current) => (list.includes(current) ? current : (list[0] ?? "")));
      },
      (e: unknown) => {
        if (active) setError(e instanceof Error ? e.message : String(e));
      },
    );
    return () => {
      active = false;
    };
  }, []);

  const save = () => {
    setSaving(true);
    setProjectEngine(project.id, value).then(onClose, (e: unknown) => {
      setSaving(false);
      setError(e instanceof Error ? e.message : String(e));
    });
  };

  const empty = versions !== null && versions.length === 0;
  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      title={t("projects.engineDialog.title", { name: project.name })}
      description={t("projects.engineDialog.description")}
      size="sm"
      footer={
        <>
          <Button variant="ghost" onClick={onClose}>
            {t("ui.cancel")}
          </Button>
          <Button variant="primary" loading={saving} disabled={!value || empty} onClick={save}>
            {t("projects.engineDialog.save")}
          </Button>
        </>
      }
    >
      <Field
        label={t("projects.engineDialog.label")}
        error={error ?? (empty ? t("projects.engineDialog.none") : undefined)}
      >
        {(ids) => (
          <Select
            id={ids.id}
            aria-describedby={ids["aria-describedby"]}
            value={value}
            onValueChange={setValue}
            disabled={!versions || empty}
            options={(versions ?? []).map((v) => ({ value: v, label: v }))}
          />
        )}
      </Field>
    </Dialog>
  );
}
