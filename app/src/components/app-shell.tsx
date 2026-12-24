import { Outlet } from "@tanstack/react-router";
import { useShortcuts } from "@/lib/shortcuts";
import { Sidebar } from "./sidebar";

export function AppShell() {
  useShortcuts();
  return (
    <div className="flex min-h-full bg-background max-[699px]:flex-col">
      <Sidebar />
      <main className="flex min-w-0 flex-1 flex-col gap-6 px-8 pt-7 pb-6 max-[860px]:px-5">
        <Outlet />
      </main>
    </div>
  );
}
