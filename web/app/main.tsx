import { createRoot } from "react-dom/client";

import { Setting } from "../design/setting.tsx";
import { App } from "./app.tsx";

const holder = document.getElementById("app");
if (holder)
  createRoot(holder).render(
    <Setting>
      <App />
    </Setting>,
  );
