import { useNavigate } from "@tanstack/react-router";
import { useEffect } from "react";
import { usePaths } from "./queries";

/** The id of the sidebar's search field; the shortcut focuses it. */
export const SEARCH_ID = "profile-search";

/** How a shortcut is written on this platform: ⌘K or Ctrl+K. */
export function useShortcutLabel(key: string): string {
  return usePaths().data?.platform === "macos" ? `⌘${key}` : `Ctrl+${key}`;
}

/** Ctrl/⌘+K searches, Ctrl/⌘+N creates a key – everywhere but under an open dialog. */
export function useShortcuts() {
  const navigate = useNavigate();
  const macos = usePaths().data?.platform === "macos";
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      // On macOS Ctrl+K and Ctrl+N edit text (delete to the end, next line).
      const command = macos ? e.metaKey && !e.ctrlKey : e.ctrlKey && !e.metaKey;
      if (!command || e.altKey || e.shiftKey || document.querySelector('[role="alertdialog"], [role="dialog"]')) return;
      const key = e.key.toLowerCase();
      if (key === "k") {
        const search = document.getElementById(SEARCH_ID) as HTMLInputElement | null;
        search?.focus();
        search?.select();
      } else if (key === "n") {
        navigate({ to: "/new" });
      } else return;
      e.preventDefault();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [navigate, macos]);
}
