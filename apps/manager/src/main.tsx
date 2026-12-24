import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "@/shared/styles/app.css";
import { App } from "@/app/app";

// No browser context menu in the application window, except when its elements are inspected (`window.rs`).
if (!("luzarixInspect" in window)) window.addEventListener("contextmenu", (event) => event.preventDefault());

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
