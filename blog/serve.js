// Serve only the blog and the documents it links to. Run from the workspace
// root: bun blog/serve.js
import { join, normalize, resolve, sep } from "node:path";

const root = resolve(import.meta.dir, "..");
const port = Number(process.env.BLOG_PORT || 3010);

function isAllowed(relative) {
  return (
    relative.startsWith("/blog/") ||
    relative === "/README.md" ||
    relative === "/APPS.md" ||
    relative === "/huginn/README.md" ||
    relative === "/lobsters/README.md" ||
    relative === "/solidus/README.md" ||
    relative === "/gem-ports/README.md" ||
    relative === "/api-probe/README.md" ||
    ((relative.startsWith("/api-probe/src/") ||
      relative.startsWith("/api-probe/tests/")) &&
      relative.endsWith(".rs")) ||
    (relative.startsWith("/docs/") && relative.endsWith(".md")) ||
    (relative.startsWith("/huginn/docs/") && relative.endsWith(".md")) ||
    (relative.startsWith("/lobsters/docs/") && relative.endsWith(".md")) ||
    (relative.startsWith("/solidus/docs/") && relative.endsWith(".md")) ||
    (relative.startsWith("/gem-ports/docs/") && relative.endsWith(".md")) ||
    (relative.startsWith("/gem-ports/src/") && relative.endsWith(".rs"))
  );
}

const server = Bun.serve({
  hostname: "127.0.0.1",
  port,
  fetch(request) {
    const pathname = decodeURIComponent(new URL(request.url).pathname);
    const relative = pathname === "/" ? "/blog/index.html" : pathname;
    if (!isAllowed(relative)) {
      return new Response("Not found", { status: 404 });
    }
    const target = normalize(join(root, relative));
    if (target !== root && !target.startsWith(root + sep)) {
      return new Response("Not found", { status: 404 });
    }
    const headers =
      target.endsWith(".md") || target.endsWith(".rs")
        ? { "content-type": "text/plain; charset=utf-8" }
        : undefined;
    return new Response(Bun.file(target), { headers });
  },
});

console.log(`Build log: http://127.0.0.1:${server.port}/blog/index.html`);
console.log("Serving the blog and its linked documents only.");
