/** The English string catalog (D10). Every UI string lives here, never inline. */
export const en = {
  "app.name": "AYLO Launcher",
  "ui.close": "Close",
  "ui.cancel": "Cancel",
  "ui.loading": "Loading…",
  "ui.dismiss": "Dismiss",
  "ui.notifications": "Notifications",
  "ui.progress.percent": "{percent}%",
  "placeholder.tagline": "Install the AYLO Engine, create a game, open the editor.",
  "placeholder.backend": "Backend",
  "placeholder.pinging": "Checking the backend…",
  "placeholder.pong": "Connected · launcher {version}",
  "placeholder.error": "The backend did not answer: {message}",
} as const;

export type MessageKey = keyof typeof en;
