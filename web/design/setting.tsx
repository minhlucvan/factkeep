import { CSPProvider } from "@base-ui/react/csp-provider";
import type { ReactNode } from "react";

import "./app.css";
import "./more.css";
import "./parts.css";
import "./shared.css";
// Not imported by the frame, or it becomes a tiny file of its own that each first page has to ask for.
import "./frame.css";

/** Stands around the whole app. Some parts of Base UI, such as its long lists, write a style of their own, which our
    safety rules refuse. No part here is one of them yet, and this keeps it so for the next one. */
export function Setting({ children }: { children: ReactNode }) {
  return <CSPProvider disableStyleElements>{children}</CSPProvider>;
}
