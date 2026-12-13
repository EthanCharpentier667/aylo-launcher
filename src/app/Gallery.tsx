// The component gallery: every component of src/components/ui in its states. Development builds only, at #gallery.
// Its strings are not in the catalog on purpose: it is a tool for developers, never shown to users.
import {
  Download,
  FolderOpen,
  FolderPlus,
  MoreHorizontal,
  Play,
  Plus,
  Settings,
  Star,
  Trash2,
} from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { Badge } from "@/components/ui/Badge";
import { Banner } from "@/components/ui/Banner";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { Checkbox } from "@/components/ui/Checkbox";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { Dialog } from "@/components/ui/Dialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/DropdownMenu";
import { EmptyState } from "@/components/ui/EmptyState";
import { Field, Input } from "@/components/ui/Field";
import { IconButton } from "@/components/ui/IconButton";
import { Progress } from "@/components/ui/Progress";
import { ProjectCover } from "@/components/ui/ProjectCover";
import { Select } from "@/components/ui/Select";
import { Skeleton } from "@/components/ui/Skeleton";
import { Switch } from "@/components/ui/Switch";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/Tabs";
import { useToast } from "@/components/ui/toast-context";
import { useTheme, type ThemeChoice } from "./theme-context";

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-4">
      <h2 className="text-lg font-semibold">{title}</h2>
      {children}
    </section>
  );
}

const names = [
  "Star Catcher",
  "Pong",
  "dungeon_crawler",
  "Neon Drift",
  "Kart Racer",
  "My First Game",
  "Orbit",
  "space-miner",
];

export default function Gallery() {
  const { choice, setChoice } = useTheme();
  const { toast } = useToast();
  const [dialog, setDialog] = useState(false);
  const [confirm, setConfirm] = useState(false);
  const [checked, setChecked] = useState(true);
  const [on, setOn] = useState(false);
  const [channel, setChannel] = useState("stable");
  const [name, setName] = useState("");

  useEffect(() => {
    const forced = window.location.hash.split("/")[1];
    if (forced === "light" || forced === "dark") setChoice(forced);
  }, [setChoice]);

  return (
    <main className="mx-auto flex max-w-5xl flex-col gap-10 p-8">
      <header className="flex items-center justify-between gap-4">
        <h1 className="text-2xl font-semibold">Components</h1>
        <div className="w-40">
          <Select
            aria-label="Theme"
            value={choice}
            onValueChange={(value) => {
              setChoice(value as ThemeChoice);
            }}
            options={[
              { value: "dark", label: "Dark" },
              { value: "light", label: "Light" },
              { value: "system", label: "System" },
            ]}
          />
        </div>
      </header>

      <Section title="Project covers">
        <div className="grid grid-cols-4 gap-4">
          {names.map((n, i) => (
            <Card key={n} className="overflow-hidden">
              <ProjectCover name={n} muted={i === 7} className="h-28" />
              <div className="flex flex-col gap-1 p-3">
                <span className="truncate text-sm font-medium">{n}</span>
                <span className="font-mono text-xs text-muted">0.1.0</span>
              </div>
            </Card>
          ))}
        </div>
      </Section>

      <Section title="Buttons">
        <div className="flex flex-wrap items-center gap-2">
          <Button variant="primary" icon={<Download />}>
            Install 0.1.0
          </Button>
          <Button icon={<FolderOpen />}>Show in folder</Button>
          <Button variant="ghost">Skip</Button>
          <Button variant="danger" icon={<Trash2 />}>
            Uninstall
          </Button>
          <Button variant="primary" loading>
            Installing…
          </Button>
          <Button disabled>Disabled</Button>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <Button size="sm" variant="primary">
            Small
          </Button>
          <Button size="md">Medium</Button>
          <Button size="lg" variant="primary" icon={<Plus />}>
            Create project
          </Button>
          <IconButton label="Settings" icon={<Settings />} />
          <IconButton label="Run game" icon={<Play />} size="sm" />
          <IconButton label="Disabled" icon={<Star />} disabled />
        </div>
      </Section>

      <Section title="Form controls">
        <div className="grid grid-cols-2 gap-6">
          <Field label="Project name" hint="Letters, digits, spaces, - and _.">
            {(ids) => (
              <Input
                id={ids.id}
                aria-describedby={ids["aria-describedby"]}
                invalid={ids.invalid}
                value={name}
                placeholder="My game"
                onChange={(e) => {
                  setName(e.target.value);
                }}
              />
            )}
          </Field>
          <Field label="Location" error="A folder named “Pong” already exists here.">
            {(ids) => (
              <Input
                id={ids.id}
                aria-describedby={ids["aria-describedby"]}
                invalid={ids.invalid}
                mono
                defaultValue="~/Games/Pong"
              />
            )}
          </Field>
          <Field label="Channel">
            {(ids) => (
              <Select
                id={ids.id}
                aria-describedby={ids["aria-describedby"]}
                value={channel}
                onValueChange={setChannel}
                options={[
                  { value: "stable", label: "Stable" },
                  { value: "preview", label: "Preview" },
                  { value: "nightly", label: "Nightly", disabled: true },
                ]}
              />
            )}
          </Field>
          <Field label="Disabled">
            {(ids) => <Input id={ids.id} disabled defaultValue="Read only" />}
          </Field>
          <Checkbox
            checked={checked}
            onCheckedChange={setChecked}
            label="Open in the editor"
            description="Starts the editor once the project is created."
          />
          <Switch
            checked={on}
            onCheckedChange={setOn}
            label="Nightly builds"
            description="Shows the rolling nightly engine in Installs."
          />
        </div>
      </Section>

      <Section title="Badges">
        <div className="flex flex-wrap gap-2">
          <Badge>Stable</Badge>
          <Badge tone="accent">
            <Star /> Default
          </Badge>
          <Badge tone="success">Installed</Badge>
          <Badge tone="warning">Missing engine</Badge>
          <Badge tone="danger">Checksum mismatch</Badge>
        </div>
      </Section>

      <Section title="Progress and loading">
        <div className="grid grid-cols-2 gap-6">
          <Progress value={42} label="Downloading 0.1.0" detail="48.2 / 115 MB · 6.1 MB/s · 11 s" />
          <Progress value={null} label="Verifying…" />
          <Progress value={100} label="Installing…" />
          <Progress value={63} label="Download failed" tone="danger" detail="Network lost" />
        </div>
        <div className="grid grid-cols-4 gap-4">
          {[0, 1, 2, 3].map((i) => (
            <div key={i} className="flex flex-col gap-2">
              <Skeleton className="h-28 rounded-card" />
              <Skeleton className="h-4 w-3/4" />
              <Skeleton className="h-3 w-1/3" />
            </div>
          ))}
        </div>
      </Section>

      <Section title="Banners">
        <Banner tone="offline" action={<Button size="sm">Retry</Button>}>
          You are offline. This list is from 12 December, 18:40.
        </Banner>
        <Banner tone="info">A new version of the launcher is ready.</Banner>
        <Banner tone="warning">The default engine 0.0.9 is older than this project.</Banner>
        <Banner tone="danger" action={<Button size="sm">Open logs</Button>}>
          The engine list could not be read: the response was not valid JSON.
        </Banner>
      </Section>

      <Section title="Tabs">
        <Tabs defaultValue="installed">
          <TabsList label="Engine versions">
            <TabsTrigger value="installed">Installed</TabsTrigger>
            <TabsTrigger value="available">Available</TabsTrigger>
          </TabsList>
          <TabsContent value="installed">
            <p className="text-muted">Two versions installed.</p>
          </TabsContent>
          <TabsContent value="available">
            <p className="text-muted">Five versions available.</p>
          </TabsContent>
        </Tabs>
      </Section>

      <Section title="Empty state">
        <Card>
          <EmptyState
            icon={<FolderPlus />}
            title="No projects yet"
            description="Create a game from a template, or add a folder that holds a project.luau."
            actions={
              <>
                <Button variant="primary" icon={<Plus />}>
                  Create a project
                </Button>
                <Button icon={<FolderOpen />}>Add an existing folder</Button>
              </>
            }
          />
        </Card>
      </Section>

      <Section title="Overlays">
        <div className="flex flex-wrap gap-2">
          <Button
            onClick={() => {
              setDialog(true);
            }}
          >
            Open a dialog
          </Button>
          <Button
            variant="danger"
            onClick={() => {
              setConfirm(true);
            }}
          >
            Remove from list…
          </Button>
          <Button
            onClick={() => {
              toast({ title: "0.1.0 installed", tone: "success" });
            }}
          >
            Success toast
          </Button>
          <Button
            onClick={() => {
              toast({ title: "Project created", description: "Star Catcher is in ~/Games." });
            }}
          >
            Info toast
          </Button>
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <IconButton label="More actions" icon={<MoreHorizontal />} noTooltip />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
              <DropdownMenuItem icon={<Play />} onSelect={() => undefined} shortcut="⌘R">
                Run game
              </DropdownMenuItem>
              <DropdownMenuItem icon={<FolderOpen />} onSelect={() => undefined}>
                Show in folder
              </DropdownMenuItem>
              <DropdownMenuItem icon={<Star />} onSelect={() => undefined} disabled>
                Change engine version
              </DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem icon={<Trash2 />} tone="danger" onSelect={() => undefined}>
                Remove from list
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </div>
        <Dialog
          open={dialog}
          onOpenChange={setDialog}
          title="New project"
          description="Pick a template, then name your game."
          footer={
            <>
              <Button
                variant="ghost"
                onClick={() => {
                  setDialog(false);
                }}
              >
                Cancel
              </Button>
              <Button variant="primary">Create project</Button>
            </>
          }
        >
          <Field label="Project name">{(ids) => <Input id={ids.id} placeholder="My game" />}</Field>
        </Dialog>
        <ConfirmDialog
          open={confirm}
          onOpenChange={setConfirm}
          title="Remove Pong from the list?"
          description="Removes the project from this list. Your files stay where they are."
          confirmLabel="Remove from list"
          onConfirm={() => new Promise((resolve) => setTimeout(resolve, 800))}
        />
      </Section>
    </main>
  );
}
