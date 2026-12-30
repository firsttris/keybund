/** What the website says about itself, for astro.config.ts, the content collection and the check. */
export const SITE = "https://firsttris.github.io/keybund";
export const REPO = "https://github.com/firsttris/keybund";
export const RELEASE = `${REPO}/releases/latest`;

export const LANGUAGES = { en: "English", de: "Deutsch" };

export const DESCRIPTION =
  "SSH key manager for Linux and macOS: one SSH key per GitHub, GitLab or Bitbucket account, per client and per server, the right Git identity per folder. Writes plain OpenSSH and Git config (Include, includeIf, core.sshCommand) – no agent, no daemon. Desktop app and CLI, written in Rust.";

/** https://schema.org/SoftwareApplication on the start page: Keybund as a free application */
const application = (lang: string, description: string) => ({
  "@context": "https://schema.org",
  "@type": "SoftwareApplication",
  name: "Keybund",
  url: `${SITE}/${lang === "en" ? "" : `${lang}/`}`,
  description,
  applicationCategory: "DeveloperApplication",
  operatingSystem: "Linux, macOS",
  inLanguage: lang,
  isAccessibleForFree: true,
  license: "https://www.gnu.org/licenses/gpl-3.0.html",
  downloadUrl: RELEASE,
  installUrl: `${SITE}/installation.html`,
  offers: { "@type": "Offer", price: "0", priceCurrency: "EUR" },
});

export const structuredData = {
  en: application("en", DESCRIPTION),
  de: application(
    "de",
    "SSH-Schlüsselverwaltung für Linux und macOS: ein SSH-Schlüssel je GitHub-, GitLab- oder Bitbucket-Konto, je Kunde und je Server, die richtige Git-Identität je Ordner. Schreibt reine OpenSSH- und Git-Konfiguration (Include, includeIf, core.sshCommand) – ohne Agent und Daemon. Desktop-App und Kommandozeile, in Rust geschrieben.",
  ),
};
