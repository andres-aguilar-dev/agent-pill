import React from "react";
import ReactDOM from "react-dom/client";
import { FloatingWidget } from "./floatingWidget/floatingWidget";
import "./floatingWidget/floatingWidget.css";
import { silenceWindowResize } from "./floatingWidget/silenceWindowResize";

silenceWindowResize();

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <FloatingWidget />
  </React.StrictMode>,
);
