import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./App";
import { loadBackend } from "./services/backend";
import "./styles/index.css";

const root = document.getElementById("root");
if (!root) throw new Error("the page has no root element");

const backend = await loadBackend();

createRoot(root).render(
  <StrictMode>
    <App backend={backend} />
  </StrictMode>,
);
