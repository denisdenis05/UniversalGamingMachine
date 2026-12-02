import React, { useEffect } from "react";
import ReactDOM from "react-dom/client";
import "@fontsource/inter/400.css";
import "@fontsource/inter/500.css";
import "@fontsource/inter/600.css";
import "./styles.css";
import App from "./App";
import { frontendReady } from "./backend";

function Ready() {
  useEffect(() => {
    void frontendReady().catch(console.error);
  }, []);
  return null;
}
class StartupBoundary extends React.Component<
  React.PropsWithChildren,
  { failed: boolean }
> {
  state = { failed: false };
  static getDerivedStateFromError() {
    return { failed: true };
  }
  componentDidCatch(error: Error) {
    console.error(error);
    void frontendReady().catch(console.error);
  }
  render() {
    return this.state.failed ? (
      <main role="alert" style={{ padding: "8vw", fontSize: "2rem" }}>
        Gaming Console could not load. Press Super + Shift + R to restart the
        shell.
      </main>
    ) : (
      this.props.children
    );
  }
}
ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <StartupBoundary>
      <App />
      <Ready />
    </StartupBoundary>
  </React.StrictMode>,
);
