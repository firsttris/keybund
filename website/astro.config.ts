// docs/ as a website at https://firsttris.github.io/keybund/; most of it comes from
// @speicherstadt/docs (Speicherstadt/bausteine). .github/workflows/docs.yml publishes it.
import { docsConfig } from "@speicherstadt/docs";
import { defineConfig } from "astro/config";
import { footer } from "./src/footer.ts";
import { nav } from "./src/nav.ts";
import { DESCRIPTION, LANGUAGES, REPO, SITE, structuredData } from "./src/site.ts";

// The preview picture of a shared link (docs/social-preview.png, scripts/screenshots.sh)
const preview = [
  ["property", "og:image:width", "1280"],
  ["property", "og:image:height", "640"],
  ["property", "og:image:alt", "Keybund: the right SSH key, automatically – a key and where it is used"],
] as const;

export default defineConfig(
  docsConfig({
    site: SITE,
    title: "Keybund",
    description: DESCRIPTION,
    languages: LANGUAGES,
    // The app's blue; as text 5.2:1 on white, 8.3:1 on black
    accent: { light: "#2563eb", dark: "#60a5fa" },
    repo: REPO,
    nav,
    // Same anchors as before and as on GitHub (umlauts stay)
    anchors: "unicode",
    // The overview only leads to the pages now
    movedAnchors: {
      overview: {
        "how-keybund-works-in-one-minute": "generated-files#what-keybund-writes",
        "who-it-is-for": "index#the-right-ssh-key-automatically",
      },
    },
    footer,
    // What the old site served from docs/; banner.png (README only) stays out
    files: ["screenshot-*.png", "social-preview.png", "assets/icon.svg"],
    pictures: "screenshot-*.png",
    previewImage: "social-preview.png",
    structuredData,
    starlight: {
      logo: { src: "../docs/assets/icon.svg" },
      head: preview.map(([key, name, content]) => ({ tag: "meta", attrs: { [key]: name, content } })),
      customCss: ["./src/styles/start.css"],
    },
  }),
);
