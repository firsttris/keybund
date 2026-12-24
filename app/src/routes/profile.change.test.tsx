import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { msg } from "@/lib/mock/backend";
import { renderApp } from "@/test/render";

const usage = () => screen.findByRole("region", { name: "Wo wird dieser Key benutzt?" });
const click = async (user: Awaited<ReturnType<typeof renderApp>>["user"], name: string) =>
  user.click(within(await usage()).getByRole("button", { name }));

describe("changing what a key is used for", () => {
  it("changes a server and forgets the test of the old address", async () => {
    const { user, backend } = await renderApp("/profile/privat", (b) => {
      b.state.lastTests.set("privat/meinserver", {
        host: "meinserver",
        success: true,
        account: null,
        message: msg("probe_loggedIn"),
        at: Date.now(),
      });
    });
    await click(user, "meinserver bearbeiten");
    const form = screen.getByRole("form", { name: "meinserver bearbeiten" });
    expect(within(form).getByLabelText("Hostname oder IP")).toHaveValue("1.2.3.4");
    expect(within(form).getByLabelText(/Alias/)).toHaveValue("meinserver");
    expect(within(form).getByLabelText("Benutzer")).toHaveValue("tristan");
    await user.clear(within(form).getByLabelText("Hostname oder IP"));
    await user.type(within(form).getByLabelText("Hostname oder IP"), "5.6.7.8");
    await user.clear(within(form).getByLabelText("Port"));
    await user.type(within(form).getByLabelText("Port"), "2200");
    await user.click(within(form).getByRole("button", { name: "Server speichern" }));
    expect(await screen.findByText(/verbindet zu tristan@5\.6\.7\.8:2200/)).toBeInTheDocument();
    expect(screen.queryByRole("form", { name: "meinserver bearbeiten" })).not.toBeInTheDocument();
    const hosts = backend.state.profiles.find((p) => p.id === "privat")!.hosts;
    expect(hosts.filter((h) => h.provider === "generic")).toEqual([
      { provider: "generic", hostname: "5.6.7.8", alias: "meinserver", user: "tristan", port: 2200, proxy_jump: null },
    ]);
    expect(backend.state.lastTests.has("privat/meinserver")).toBe(false);
  });

  it("keeps the form and the server when the change is refused, cancel leaves all as it was", async () => {
    const { user, backend } = await renderApp("/profile/privat");
    const before = structuredClone(backend.state.profiles);
    await click(user, "meinserver bearbeiten");
    const form = screen.getByRole("form", { name: "meinserver bearbeiten" });
    await user.clear(within(form).getByLabelText(/Alias/));
    await user.type(within(form).getByLabelText(/Alias/), "mein server");
    await user.click(within(form).getByRole("button", { name: "Server speichern" }));
    expect(await within(await usage()).findByRole("alert")).toHaveTextContent("mein server");
    expect(form).toBeInTheDocument();
    await user.click(within(form).getByRole("button", { name: "Abbrechen" }));
    expect(await screen.findByRole("button", { name: "meinserver bearbeiten" })).toBeInTheDocument();
    expect(backend.state.profiles).toEqual(before);
  });

  it("changes a git account and keeps the user it has in profiles.toml", async () => {
    const { user, backend } = await renderApp("/profile/kunde-b", (b) => {
      b.state.profiles.find((p) => p.id === "kunde-b")!.hosts[0].user = "git";
    });
    await click(user, "github.com bearbeiten");
    const form = screen.getByRole("form", { name: "github.com bearbeiten" });
    expect(within(form).queryByLabelText("Benutzer")).not.toBeInTheDocument();
    await user.type(within(form).getByLabelText(/Alias/), "github-b");
    await user.click(within(form).getByRole("button", { name: "Konto speichern" }));
    expect(await screen.findByRole("button", { name: "Konto github-b entfernen" })).toBeInTheDocument();
    expect(backend.state.profiles.find((p) => p.id === "kunde-b")!.hosts).toEqual([
      { provider: "github", hostname: "github.com", alias: "github-b", user: "git", port: null, proxy_jump: null },
    ]);
  });

  it("changes a git folder in place", async () => {
    const { user, backend } = await renderApp("/profile/privat");
    await click(user, "Ordner ~/dev/privat/ ändern");
    const form = screen.getByRole("form", { name: "Ordner ~/dev/privat/ ändern" });
    const input = within(form).getByLabelText("Ordner");
    expect(within(form).getByText(/Keybund verschiebt keine Repos/)).toBeInTheDocument();
    await user.clear(input);
    expect(within(form).getByRole("button", { name: "Ordner speichern" })).toBeDisabled();
    await user.type(input, "~/code/privat");
    await user.click(within(form).getByRole("button", { name: "Ordner speichern" }));
    expect(await screen.findByText("~/code/privat/")).toBeInTheDocument();
    expect(backend.state.profiles.find((p) => p.id === "privat")!.folders).toEqual(["~/code/privat/"]);
  });

  it("changes name and colour, not the id", async () => {
    const { user, backend } = await renderApp("/profile/privat");
    await user.click(await screen.findByRole("button", { name: "Name und Farbe ändern" }));
    const form = screen.getByRole("form", { name: "Name und Farbe ändern" });
    await user.clear(within(form).getByLabelText("Name"));
    expect(within(form).getByRole("button", { name: "Name speichern" })).toBeDisabled();
    await user.type(within(form).getByLabelText("Name"), "Zuhause");
    await user.click(within(form).getByRole("radio", { name: "Violett" }));
    await user.click(within(form).getByRole("button", { name: "Name speichern" }));
    expect(await screen.findByRole("heading", { level: 1, name: "Zuhause" })).toBeInTheDocument();
    expect(backend.state.profiles.find((p) => p.id === "privat")).toMatchObject({ name: "Zuhause", color: "violet" });
  });
});

describe("opening a server", () => {
  it("opens the terminal and the file manager, only for servers", async () => {
    const { user, backend } = await renderApp("/profile/privat");
    await click(user, "Terminal");
    await waitFor(() => expect(backend.state.openedServers).toEqual(["ssh meinserver"]));
    await click(user, "Dateien");
    await waitFor(() => expect(backend.state.openedServers).toEqual(["ssh meinserver", "sftp://meinserver"]));
    // One server, so one button each: the GitHub row has none.
    expect(within(await usage()).getAllByRole("button", { name: "Terminal" })).toHaveLength(1);
  });

  it("asks for an unknown host key first", async () => {
    const { user, backend } = await renderApp("/profile/privat", (b) => {
      b.state.knownHosts = [];
    });
    await click(user, "Terminal");
    let dialog = await screen.findByRole("alertdialog");
    await user.click(within(dialog).getByRole("button", { name: "Abbrechen" }));
    expect(await screen.findByText("Host-Key nicht bestätigt – keine Verbindung aufgebaut.")).toBeInTheDocument();
    expect(screen.queryByText(/Von Hand/)).not.toBeInTheDocument();
    expect(backend.state.openedServers).toEqual([]);
    await click(user, "Terminal");
    dialog = await screen.findByRole("alertdialog");
    await user.click(within(dialog).getByRole("button", { name: "Fingerprint stimmt" }));
    await waitFor(() => expect(backend.state.openedServers).toEqual(["ssh meinserver"]));
  });

  it("names the command when no terminal is found", async () => {
    const { user } = await renderApp("/profile/privat", (b) => {
      b.state.openFails = true;
    });
    await click(user, "Terminal");
    expect(await screen.findByText(/„xdg-terminal-exec“ nicht gefunden/)).toBeInTheDocument();
    expect(screen.getByText("Von Hand geht es mit ssh meinserver")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Kopieren" }));
    expect(await navigator.clipboard.readText()).toBe("ssh meinserver");
  });
});

// sonner hides toasts behind each other from the pointer; in jsdom, without heights, that is every toast.
const undo = (button: HTMLElement) => fireEvent.click(button);

describe("removing a use", () => {
  it("takes effect at once and can be undone, at the same place", async () => {
    const { user, backend } = await renderApp("/profile/privat");
    const hosts = () => backend.state.profiles.find((p) => p.id === "privat")!.hosts;
    const before = structuredClone(hosts());
    await click(user, "Konto github.com entfernen");
    expect(await screen.findByText("Entfernt: github.com")).toBeInTheDocument();
    expect(hosts()).toHaveLength(before.length - 1);
    undo(await screen.findByRole("button", { name: "Rückgängig" }));
    await waitFor(() => expect(hosts()).toEqual(before));
  });

  it("brings a folder back, but not twice", async () => {
    const { user, backend } = await renderApp("/profile/acme");
    const acme = () => backend.state.profiles.find((p) => p.id === "acme")!;
    await click(user, "Ordner ~/dev/acme/ entfernen");
    const button = await screen.findByRole("button", { name: "Rückgängig" });
    // Meanwhile added again, e.g. from the command line.
    acme().folders = ["~/dev/acme/"];
    undo(button);
    await screen.findByText("Gespeichert");
    expect(acme().folders).toEqual(["~/dev/acme/"]);
  });
});

it("an archived key shows its uses as history", async () => {
  await renderApp("/profile/altprojekt");
  const card = await usage();
  expect(card).toHaveTextContent("Dafür war der Key da, bevor du ihn archiviert hast.");
  expect(card).toHaveTextContent("~/dev/altprojekt/");
  expect(card).not.toHaveTextContent("nutzen diesen Key");
  expect(screen.queryByRole("button", { name: "Key austauschen …" })).not.toBeInTheDocument();
});

it("switches repositories in the key's folder from HTTPS to SSH", async () => {
  const { user, backend } = await renderApp("/profile/acme");
  const note = await screen.findByRole("region", { name: "1 Repo nutzt HTTPS statt SSH" });
  expect(note).toHaveTextContent("~/dev/acme/altes-repo (origin)");
  expect(note).toHaveTextContent("git@gitlab.kunde.de:team/altes-repo.git");
  await user.click(within(note).getByRole("button", { name: "Auf SSH umstellen" }));
  await waitFor(() => expect(note).not.toBeInTheDocument());
  expect(backend.state.httpsRepos.size).toBe(0);
});
