import {
  createHashHistory,
  createRootRoute,
  createRoute,
  createRouter,
  Outlet,
  type RouterHistory,
} from "@tanstack/react-router";
import { AppShell } from "./components/app-shell";
import { PURPOSES, type Purpose } from "./lib/categories";
import { ApplyPage } from "./routes/apply";
import { ClonePage } from "./routes/clone";
import { DoctorPage } from "./routes/doctor";
import { HomePage } from "./routes/home";
import { ImportPage } from "./routes/import";
import { NewKeyPage } from "./routes/new-key";
import { ProfilePage } from "./routes/profile";
import { SettingsPage } from "./routes/settings";
import { SshKeysPage } from "./routes/ssh-keys";
import { TransferPage } from "./routes/transfer";
import { UninstallPage } from "./routes/uninstall";
import { WhichPage } from "./routes/which";

const rootRoute = createRootRoute({ component: Outlet });

const shell = createRoute({ getParentRoute: () => rootRoute, id: "shell", component: AppShell });

const homeRoute = createRoute({ getParentRoute: () => shell, path: "/", component: HomePage });

const profileRoute = createRoute({
  getParentRoute: () => shell,
  path: "/profile/$id",
  // `add` opens the form for a new use right away ("Neuer Key" → "Server").
  validateSearch: (search: Record<string, unknown>): { add?: Purpose } => {
    const add = PURPOSES.find((p) => p === search.add);
    return add ? { add } : {};
  },
  component: function Profile() {
    const { id } = profileRoute.useParams();
    const { add } = profileRoute.useSearch();
    return <ProfilePage id={id} add={add} />;
  },
});

const applyRoute = createRoute({ getParentRoute: () => shell, path: "/apply", component: ApplyPage });
const cloneRoute = createRoute({ getParentRoute: () => shell, path: "/clone", component: ClonePage });
const doctorRoute = createRoute({ getParentRoute: () => shell, path: "/doctor", component: DoctorPage });
const settingsRoute = createRoute({ getParentRoute: () => shell, path: "/settings", component: SettingsPage });
const sshKeysRoute = createRoute({ getParentRoute: () => shell, path: "/ssh-keys", component: SshKeysPage });
const importRoute = createRoute({ getParentRoute: () => shell, path: "/import", component: ImportPage });
const transferRoute = createRoute({ getParentRoute: () => shell, path: "/transfer", component: TransferPage });
const uninstallRoute = createRoute({ getParentRoute: () => shell, path: "/uninstall", component: UninstallPage });

const newRoute = createRoute({
  getParentRoute: () => shell,
  path: "/new",
  validateSearch: (search: Record<string, unknown>): { key?: string } =>
    typeof search.key === "string" ? { key: search.key } : {},
  component: function New() {
    const { key } = newRoute.useSearch();
    // From "Als Key übernehmen" to "Neuer Key" starts a fresh form.
    return <NewKeyPage key={key ?? ""} existingKey={key} />;
  },
});

const whichRoute = createRoute({
  getParentRoute: () => shell,
  path: "/which",
  validateSearch: (search: Record<string, unknown>): { q?: string } =>
    typeof search.q === "string" ? { q: search.q } : {},
  component: function Which() {
    const { q } = whichRoute.useSearch();
    // A new query from the sidebar search starts a fresh page.
    return <WhichPage key={q} initial={q} />;
  },
});

const routeTree = rootRoute.addChildren([
  shell.addChildren([
    homeRoute,
    profileRoute,
    newRoute,
    applyRoute,
    cloneRoute,
    doctorRoute,
    settingsRoute,
    sshKeysRoute,
    importRoute,
    transferRoute,
    uninstallRoute,
    whichRoute,
  ]),
]);

export function createAppRouter(history: RouterHistory = createHashHistory()) {
  return createRouter({ routeTree, history, defaultPreload: false });
}

declare module "@tanstack/react-router" {
  interface Register {
    router: ReturnType<typeof createAppRouter>;
  }
}
