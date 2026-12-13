// Runs before the first paint so the window never flashes the wrong theme. Kept in step with src/app/theme.tsx.
(function () {
  var choice = "dark";
  try {
    var stored = localStorage.getItem("aylo.theme");
    if (stored === "light" || stored === "dark" || stored === "system") choice = stored;
  } catch {
    // Storage unavailable: keep the default.
  }
  var theme =
    choice === "system"
      ? window.matchMedia("(prefers-color-scheme: light)").matches
        ? "light"
        : "dark"
      : choice;
  document.documentElement.dataset.theme = theme;
})();
