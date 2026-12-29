import { createRoot } from "react-dom/client";

import { Setting } from "../design/setting.tsx";
import { App } from "./app.tsx";
import { showColours } from "./look.ts";

// Before anything is drawn, so that a dark page does not begin in white.
showColours();
const holder = document.getElementById("app");
if (holder)
  createRoot(holder).render(
    <Setting>
      <App />
    </Setting>,
  );
