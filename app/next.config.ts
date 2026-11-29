import path from "node:path";
import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  experimental: {
    agentFeedback: true,
    // El cliente Codama (@orbitquest/oq-core) es un symlink a ../clients/js.
    turbopackAdditionalRoots: {
      clients: { path: path.join(__dirname, "../clients") },
    },
  },
  // Exporta TypeScript sin compilar.
  transpilePackages: ["@orbitquest/oq-core"],
  cacheComponents: true,
  partialPrefetching: true,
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
