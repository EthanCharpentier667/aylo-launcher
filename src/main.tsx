import { StrictMode, Suspense, lazy } from "react";
import { createRoot } from "react-dom/client";
import { App } from "@/app/App";
import { ErrorBoundary } from "@/app/ErrorBoundary";
import { Providers } from "@/app/Providers";
import "./styles.css";

// The component gallery exists in development builds only: `pnpm tauri dev`, then open #gallery
// (#gallery/light or #gallery/dark to force a theme, for screenshots).
const Gallery = import.meta.env.DEV ? lazy(() => import("@/app/Gallery")) : null;

const root = document.getElementById("root");
if (!root) throw new Error("The #root element is missing from index.html.");

createRoot(root).render(
  <StrictMode>
    <ErrorBoundary>
      <Providers>
        {Gallery && window.location.hash.startsWith("#gallery") ? (
          <Suspense>
            <Gallery />
          </Suspense>
        ) : (
          <App />
        )}
      </Providers>
    </ErrorBoundary>
  </StrictMode>,
);
