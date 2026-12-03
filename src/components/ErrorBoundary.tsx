import { Component } from "react";
import type { ErrorInfo, ReactNode } from "react";

interface Props {
  children: ReactNode;
}

interface State {
  error: Error | null;
}

/**
 * Catches render failures so a bug in one panel cannot blank the whole window.
 * The fallback deliberately offers a reload rather than a stack trace.
 */
export class ErrorBoundary extends Component<Props, State> {
  override state: State = { error: null };

  static getDerivedStateFromError(error: Error): State {
    return { error };
  }

  override componentDidCatch(error: Error, info: ErrorInfo): void {
    console.error("unhandled render error", error, info.componentStack);
  }

  override render() {
    if (this.state.error) {
      return (
        <div className="grid h-full place-items-center bg-surface px-6 text-center">
          <div className="max-w-sm space-y-3">
            <h1 className="text-base font-semibold text-ink">Something went wrong</h1>
            <p className="text-xs leading-5 text-ink-soft">{this.state.error.message}</p>
            <button
              type="button"
              className="rounded-control bg-accent px-3 py-1.5 text-xs font-medium text-surface"
              onClick={() => {
                window.location.reload();
              }}
            >
              Reload
            </button>
          </div>
        </div>
      );
    }

    return this.props.children;
  }
}
