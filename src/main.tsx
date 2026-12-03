import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "@/App";
import { initTheme } from "@/stores/theme";
import "@/styles/global.css";

const container = document.getElementById("root");

if (!container) {
  throw new Error("Root container #root is missing from index.html");
}

// Apply the stored theme before the first render so there is no flash.
initTheme();

createRoot(container).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
