import type { Nav } from "@speicherstadt/docs";

/**
 * The sidebar: file without .md, then its English and German name, also the title of a page without its own `title:`.
 * A new page in docs/ is added here.
 */
export const nav: Nav = [
  ["index", "Start", "Start"],
  ["overview", "Overview", "Übersicht"],
  {
    label: ["Getting started", "Loslegen"],
    items: [
      ["installation", "Installation", "Installation"],
      ["getting-started", "First steps", "Erste Schritte"],
      ["guides", "Common setups", "Typische Einrichtungen"],
    ],
  },
  {
    label: ["Using it", "Benutzen"],
    items: [
      ["app", "The app", "Die App"],
      ["command-line", "Command line", "Kommandozeile"],
      ["configuration", "Configuration", "Konfiguration"],
      ["troubleshooting", "Troubleshooting", "Fehlersuche"],
      ["faq", "FAQ", "FAQ"],
    ],
  },
  {
    label: ["How it works", "So funktioniert es"],
    items: [
      ["generated-files", "What Keybund writes", "Was Keybund schreibt"],
      ["security", "Security and host keys", "Sicherheit und Host-Schlüssel"],
      ["architecture", "Architecture", "Architektur"],
      ["modules", "Modules", "Module"],
    ],
  },
  {
    label: ["Development", "Entwicklung"],
    items: [
      ["development", "Development", "Entwicklung"],
      ["testing", "Testing", "Tests"],
      ["review-2026-10", "Review 2026-10", "Review 2026-10"],
    ],
  },
];
