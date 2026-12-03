import { useCallback, useEffect, useState } from "react";
import { chooseDestination, getDestination } from "@/lib/settings-commands";

/** The backup destination, with a folder picker. */
export function useDestination() {
  const [destination, setDestination] = useState("");

  useEffect(() => {
    let active = true;
    void getDestination()
      .then((value) => {
        if (active) setDestination(value);
      })
      .catch(() => {
        // The default is shown once the backend answers; a failure here is not fatal.
      });
    return () => {
      active = false;
    };
  }, []);

  const choose = useCallback(async () => {
    const next = await chooseDestination();
    if (next) setDestination(next);
    return next;
  }, []);

  return { destination, choose };
}
