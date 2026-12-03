import { useEffect, useState } from "react";

export type Route = { name: "home" } | { name: "kitchen-sink" };

/** Pure path -> route mapping, exported so it can be tested without a window. */
export function routeFromPath(path: string): Route {
  return path === "/kitchen-sink" ? { name: "kitchen-sink" } : { name: "home" };
}

/**
 * Minimal history-based router. Enough for the dev-only gallery route; the
 * real pages arrive with their features.
 */
export function useRoute(): Route {
  const [route, setRoute] = useState(() => routeFromPath(window.location.pathname));

  useEffect(() => {
    const update = () => setRoute(routeFromPath(window.location.pathname));

    window.addEventListener("popstate", update);
    window.addEventListener("gitsafe:navigate", update);
    return () => {
      window.removeEventListener("popstate", update);
      window.removeEventListener("gitsafe:navigate", update);
    };
  }, []);

  return route;
}

export function navigate(path: string): void {
  if (window.location.pathname !== path) {
    window.history.pushState(null, "", path);
  }
  window.dispatchEvent(new Event("gitsafe:navigate"));
}
