import type { Footer } from "@speicherstadt/docs";
import { RELEASE, REPO } from "./site.ts";

export const footer: Footer = {
  claim: { en: "The right SSH key, automatically.", de: "Automatisch der richtige SSH-Schlüssel." },
  columns: [
    {
      title: { en: "Project", de: "Projekt" },
      links: [
        { label: { en: "Source on GitHub", de: "Quellcode auf GitHub" }, href: REPO },
        { label: { en: "Latest release", de: "Neueste Version" }, href: RELEASE },
      ],
    },
  ],
  legal: {
    text: { en: "License GPL-3.0 · © Tristan Teufel and contributors", de: "Lizenz GPL-3.0 · © Tristan Teufel und Mitwirkende" },
    links: [],
  },
};
