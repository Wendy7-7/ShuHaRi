import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
// @ts-expect-error type error without @types/node package
import process from "node:process";
// @ts-expect-error type error without @types/node package
import path from "node:path";
const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [react()],
  // 允许用 VITE_CACHE_DIR 指定依赖预构建缓存目录（受限环境里默认目录可能无法清空）
  cacheDir: process.env.VITE_CACHE_DIR || "node_modules/.vite",

  resolve: {
    alias: {
      // monaco-vim 深度引用 monaco-editor 内部 esm 子路径，
      // 新版 monaco-editor 的 exports 字段不暴露它们；
      // 别名到包目录绕过 exports，直接走文件系统解析
      "monaco-editor": path.resolve(process.cwd(), "node_modules/monaco-editor"),
    },
  },

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching `src-tauri`
      ignored: ["**/src-tauri/**"],
    },
  },
}));
