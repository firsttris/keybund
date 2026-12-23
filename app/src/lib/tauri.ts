import { open, save } from "@tauri-apps/plugin-dialog";

/** Lets the user pick a directory; returns `null` if cancelled. */
export async function pickFolder(defaultPath?: string): Promise<string | null> {
  const result = await open({ directory: true, multiple: false, defaultPath });
  return typeof result === "string" ? result : null;
}

const exportFilter = [{ name: "Keybund", extensions: ["toml"] }];

/** Where to save the settings for another computer; `null` if cancelled. */
export async function pickExportTarget(): Promise<string | null> {
  return save({ defaultPath: "keybund-export.toml", filters: exportFilter });
}

/** The file another computer exported; `null` if cancelled. */
export async function pickExportFile(): Promise<string | null> {
  const result = await open({ directory: false, multiple: false, filters: exportFilter });
  return typeof result === "string" ? result : null;
}
