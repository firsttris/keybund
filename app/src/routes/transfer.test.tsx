import { screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/test/render";

const FILE = "/home/tristan/keybund-export.toml";

describe("moving to another computer", () => {
  it("exports in the settings and imports it on an empty computer", async () => {
    const first = await renderApp("/settings");
    const card = await screen.findByRole("region", { name: "Auf einen anderen Rechner übertragen" });
    await waitFor(() => expect(within(card).getByRole("button", { name: "Exportieren …" })).toBeEnabled());
    await first.user.click(within(card).getByRole("button", { name: "Exportieren …" }));
    expect(await screen.findByText(FILE)).toBeInTheDocument();
    const exported = first.backend.state.exports.get(FILE)!;
    const before = structuredClone(first.backend.state.profiles);
    first.unmount();

    const { user, backend, router } = await renderApp("/", (b) => {
      Object.assign(b.state, { profiles: [], defaultProfile: null, sshBlocks: [], keys: new Map() });
      b.state.exports.set(FILE, exported);
    });
    await user.click(await screen.findByRole("link", { name: "Von einem anderen Rechner" }));
    expect(router.state.location.pathname).toBe("/transfer");
    await user.click(screen.getByRole("button", { name: "Datei wählen …" }));
    const acme = await screen.findByRole("region", { name: "Acme" });
    expect(acme).toHaveTextContent("Key-Datei fehlt noch: nach ~/.ssh/acme_ed25519 kopieren");
    await user.click(screen.getByRole("button", { name: "4 Einträge importieren" }));
    const status = await screen.findByText("4 Einträge importiert");
    expect(status.closest("[role=status]")).toHaveTextContent("~/.ssh/acme_ed25519");
    expect(backend.state.profiles).toEqual(before);
    expect(backend.state.defaultProfile).toBe("privat");
    // The missing file shows on the key page until it is copied.
    await user.click(screen.getByRole("link", { name: "Acme öffnen" }));
    expect(await screen.findByText("Key-Datei fehlt")).toBeInTheDocument();
  });

  it("replaces an entry that differs here only when chosen", async () => {
    const { user, backend } = await renderApp("/transfer");
    await user.click(await screen.findByRole("button", { name: "Datei wählen …" }));
    // The demo file: one entry as here, one changed, one new.
    expect(await screen.findByRole("checkbox", { name: "Kunde B importieren" })).toBeDisabled();
    const acme = screen.getByRole("checkbox", { name: "Acme importieren" });
    expect(acme).not.toBeChecked();
    expect(screen.getByRole("checkbox", { name: "Heimserver importieren" })).toBeChecked();
    expect(screen.getByRole("button", { name: "1 Eintrag importieren" })).toBeEnabled();
    await user.click(acme);
    await user.click(screen.getByRole("button", { name: "2 Einträge importieren" }));
    expect(await screen.findByText("2 Einträge importiert")).toBeInTheDocument();
    expect(backend.state.profiles.find((p) => p.id === "acme")!.folders).toEqual(["~/work/acme/"]);
    expect(backend.state.profiles.map((p) => p.id)).toContain("heimserver");
    // Choosing the same file again: nothing left to do.
    await user.click(screen.getByRole("button", { name: "Datei wählen …" }));
    expect(await screen.findByText("Alle Einträge der Datei gibt es hier schon.")).toBeInTheDocument();
  });

  it("explains a wrong file and does nothing when the dialog is cancelled", async () => {
    const { user, backend } = await renderApp("/transfer", (b) => {
      b.state.dialogFile = null;
    });
    await user.click(await screen.findByRole("button", { name: "Datei wählen …" }));
    expect(screen.queryByRole("region", { name: "Einträge der Datei" })).not.toBeInTheDocument();
    backend.state.dialogFile = "/home/tristan/.ssh/id_ed25519";
    await user.click(screen.getByRole("button", { name: "Datei wählen …" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Das ist keine Export-Datei von Keybund");
  });

  it("shows a clash with an entry that is here", async () => {
    const { user, backend } = await renderApp("/transfer", (b) => {
      b.state.exports.get(FILE)!.profiles.find((p) => p.id === "heimserver")!.hosts[0].alias = "meinserver";
    });
    const count = backend.state.profiles.length;
    await user.click(await screen.findByRole("button", { name: "Datei wählen …" }));
    await user.click(await screen.findByRole("button", { name: "1 Eintrag importieren" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("gehört schon zu einem anderen Key");
    expect(backend.state.profiles).toHaveLength(count);
  });
});
