import { Component, type ReactNode } from "react";

/** Keeps a viewer that crashes from leaving an empty window. */
export class ViewerBoundary extends Component<{ fallback: ReactNode; children: ReactNode }, { failed: boolean }> {
  override state = { failed: false };

  static getDerivedStateFromError() {
    return { failed: true };
  }

  override componentDidCatch(error: unknown) {
    console.error("a viewer failed", error);
  }

  override render() {
    return this.state.failed ? this.props.fallback : this.props.children;
  }
}
