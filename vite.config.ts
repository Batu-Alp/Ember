import { defineConfig } from "vite";

// Tauri expects a fixed port and must not have Vite clear the terminal (Rust errors would vanish).
export default defineConfig({
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  build: {
    target: "es2022",
  },
});
