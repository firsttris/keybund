import { screen, waitFor, within } from "@testing-library/react";
import { expect, it } from "vitest";
import { renderApp } from "@/test/render";

async function start(id: string) {
  const app = await renderApp(`/profile/${id}`);
  await app.user.click(await screen.findByRole("button", { name: "Key austauschen …" }));
  await app.user.click(screen.getByRole("button", { name: "Neuen Key erstellen" }));
  const card = await screen.findByRole("region", { name: "Der Key wird ausgetauscht" });
  return { ...app, card, profile: () => app.backend.state.profiles.find((p) => p.id === id)! };
}

it("adds the new key everywhere, tests it and switches", async () => {
  const { user, backend, card, profile } = await start("privat");
  const old = profile().key.path;
  const next = profile().next_key!.path;
  const [github, server] = within(card).getAllByRole("listitem");

  await user.click(within(server).getByRole("button", { name: "Auf Server eintragen" }));
  await waitFor(() => expect(server).toHaveTextContent("Anmeldung erfolgreich"));

  await user.click(within(github).getByRole("button", { name: "Testen" }));
  await waitFor(() => expect(github).toHaveTextContent("kennt diesen Key nicht"));
  await user.click(within(github).getByRole("button", { name: "Kopieren und Seite öffnen" }));
  await waitFor(() => expect(backend.state.openedUrls).toEqual(["https://github.com/settings/ssh/new"]));
  expect(backend.state.clipboard).toBe(await backend.invoke("copy_public_key", { id: "privat", next: true }));
  // Everything still uses the old key.
  expect(profile().key.path).toBe(old);

  backend.state.accountKeys.push(`github.com:${next}`);
  await user.click(within(github).getByRole("button", { name: "Testen" }));
  await waitFor(() => expect(github).toHaveTextContent("Verbunden als @tristan"));
  await user.click(within(card).getByRole("button", { name: "Umstellen" }));
  await waitFor(() => expect(card).not.toBeInTheDocument());
  expect(profile()).toMatchObject({ key: { path: next }, next_key: null });
  expect(backend.state.keys.has("~/.ssh/archive/privat_ed25519")).toBe(true);
});

it("asks before switching to a key that does not work everywhere", async () => {
  const { user, card, profile } = await start("acme");
  await user.click(within(card).getByRole("button", { name: "Umstellen" }));
  expect(await screen.findByRole("alertdialog")).toHaveTextContent("gitlab.kunde.de");
  await user.click(screen.getByRole("button", { name: "Abbrechen" }));
  expect(profile().next_key).not.toBeNull();
});

it("cancelling deletes the new key", async () => {
  const { user, backend, card, profile } = await start("acme");
  const next = profile().next_key!.path;
  await user.click(within(card).getByRole("button", { name: "Austausch abbrechen" }));
  await waitFor(() => expect(card).not.toBeInTheDocument());
  expect(backend.state.keys.has(next)).toBe(false);
  expect(profile().key.path).toBe("~/.ssh/acme_ed25519");
});
