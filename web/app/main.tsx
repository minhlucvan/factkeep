import { createRoot } from "react-dom/client";

import "../design/base.css";

/** No address leads here yet. The first page of the app takes this place. */
function App() {
  return <h1>Factkeep</h1>;
}

const main = document.getElementById("main");
if (main) createRoot(main).render(<App />);
