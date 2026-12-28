# components/ui

The design system (LCH-03). Screens assemble these components and never style raw elements with their own colours,
fonts or radii: the tokens are in `src/styles.css`, the rules in `docs/design.md` (Design system).

| Component | Use |
|---|---|
| `Button` | `primary` (one per view), `secondary`, `ghost`, `danger`; `sm`, `md`, `lg`; `loading` |
| `IconButton` | An icon alone, with a required `label` (tooltip and accessible name) |
| `Field`, `Input` | A label, a control and its hint or error, tied for screen readers |
| `Select`, `Checkbox`, `Switch` | Radix-based form controls |
| `Card`, `Badge`, `Progress`, `Skeleton` | Surfaces and status |
| `Dialog`, `ConfirmDialog` | Modals; focus is trapped and given back; Cancel is focused first in a confirmation |
| `DropdownMenu`, `Tooltip`, `Tabs` | Radix menus, tooltips and tabs |
| `ContextMenu` | The menu of a right-click; what it holds is also in a `⋯` menu or a button |
| `EmptyState`, `Banner` | Empty screens with their action; screen-wide messages (offline, errors) |
| `ToastProvider`, `useToast` | Results that need no action; 5 s, paused while hovered, three at most |
| `ProjectCover`, `coverFor` | The generated cover of a project |

Import each component from its own file (no barrel), so a screen only pulls what it uses.
