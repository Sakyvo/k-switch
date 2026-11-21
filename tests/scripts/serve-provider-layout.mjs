import { createServer } from "vite";
import react from "@vitejs/plugin-react";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const server = await createServer({
  configFile: false,
  root,
  cacheDir: path.join(root, ".target/vitest/166-176/vite-cache"),
  plugins: [
    react(),
    {
      name: "provider-layout-fixture",
      configureServer(server) {
        server.middlewares.use(async (req, res, next) => {
          if (req.url?.split("?")[0] !== "/") return next();
          res.setHeader("Content-Type", "text/html");
          res.end(await server.transformIndexHtml(req.url,
            '<!doctype html><html lang="zh"><head><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>Provider layout fixture</title></head><body><div id="root"></div><script type="module" src="/tests/fixtures/provider-layout.tsx"></script></body></html>',
          ));
        });
      },
    },
  ],
  resolve: { alias: { "@": path.join(root, "src") } },
  server: { host: "127.0.0.1", port: 4317, strictPort: true, open: false },
});
await server.listen();
console.log("Provider fixture: http://127.0.0.1:4317/?app=claude (synthetic IPC only)");
