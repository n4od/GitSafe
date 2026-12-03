import { afterEach, describe, expect, it } from "vitest";
import { toast, useToastStore } from "@/stores/toasts";

describe("toasts", () => {
  afterEach(() => {
    useToastStore.setState({ toasts: [] });
  });

  it("adds a toast with a generated id", () => {
    const id = toast("info", "Hello");
    const [item] = useToastStore.getState().toasts;

    expect(item?.id).toBe(id);
    expect(item?.title).toBe("Hello");
  });

  it("keeps at most three visible", () => {
    toast("info", "One");
    toast("info", "Two");
    toast("info", "Three");
    toast("info", "Four");

    expect(useToastStore.getState().toasts.map((item) => item.title)).toEqual([
      "Two",
      "Three",
      "Four",
    ]);
  });

  it("dismisses by id", () => {
    const id = toast("info", "Bye");
    useToastStore.getState().dismiss(id);

    expect(useToastStore.getState().toasts).toHaveLength(0);
  });
});
