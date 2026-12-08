// Serve the workspace root so post links like ../APPS.md resolve.
// Run from the workspace root: bun blog/serve.js
import { join, normalize, resolve, sep } from "node:path";

const root = resolve(import.meta.dir, "..");
const port = Number(process.env.BLOG_PORT || 3010);

const server = Bun.serve({
  port,
  fetch(request) {
    const pathname = decodeURIComponent(new URL(request.url).pathname);
    const relative = pathname === "/" ? "/blog/index.html" : pathname;
    const target = normalize(join(root, relative));
    if (target !== root && !target.startsWith(root + sep)) {
      return new Response("Not found", { status: 404 });
    }
    const headers = target.endsWith(".md")
      ? { "content-type": "text/plain; charset=utf-8" }
      : undefined;
    return new Response(Bun.file(target), { headers });
  },
});

console.log(`Build log: http://127.0.0.1:${server.port}/blog/index.html`);
console.log("Serve the workspace root so ../ links work.");
