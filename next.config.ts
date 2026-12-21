import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  // Tauri serves the static export from `out/` (build.frontendDist).
  output: "export",
  images: {
    // The default Next.js image loader needs a server; static export requires this.
    unoptimized: true,
  },
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
    },
  },
};

export default nextConfig;
