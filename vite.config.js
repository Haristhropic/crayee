import fs from "node:fs";
import path from "node:path";
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

function serveMusicDir() {
  const musicDir = path.resolve(import.meta.dirname, "music");

  const handler = (req, res, next) => {
    const urlPath = (req.url || "").split("?")[0];
    if (!urlPath.startsWith("/music/")) return next();

    const relPath = decodeURIComponent(urlPath.slice("/music/".length));
    const filePath = path.resolve(musicDir, relPath);
    if (!filePath.startsWith(musicDir + path.sep) || !fs.existsSync(filePath)) {
      res.statusCode = 404;
      res.end("Not found");
      return;
    }

    const stat = fs.statSync(filePath);
    const total = stat.size;
    const range = req.headers.range;
    res.setHeader("Content-Type", "audio/mpeg");
    res.setHeader("Accept-Ranges", "bytes");

    if (range) {
      const [startStr, endStr] = range.replace(/bytes=/, "").split("-");
      const start = Number.parseInt(startStr, 10) || 0;
      const end = endStr ? Number.parseInt(endStr, 10) : total - 1;
      res.statusCode = 206;
      res.setHeader("Content-Range", `bytes ${start}-${end}/${total}`);
      res.setHeader("Content-Length", end - start + 1);
      fs.createReadStream(filePath, { start, end }).pipe(res);
    } else {
      res.setHeader("Content-Length", total);
      fs.createReadStream(filePath).pipe(res);
    }
  };

  return {
    name: "serve-music-dir",
    configureServer(server) {
      server.middlewares.use(handler);
    },
    configurePreviewServer(server) {
      server.middlewares.use(handler);
    },
    closeBundle() {
      const destDir = path.resolve(import.meta.dirname, "dist", "music");
      if (fs.existsSync(musicDir)) {
        fs.cpSync(musicDir, destDir, { recursive: true });
      }
    },
  };
}

export default defineConfig({
  plugins: [react(), serveMusicDir()],
  publicDir: false,
});
