import React from "react";
import ReactDOM from "react-dom/client";
import "./zen-ui/tokens.generated.css";
import "./zen-ui/zen-ui.css";
import "./styles/studio.css";
import App from "./App";
import { ContextMenuProvider } from "./zen-ui";

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <ContextMenuProvider>
      <App />
    </ContextMenuProvider>
  </React.StrictMode>
);
