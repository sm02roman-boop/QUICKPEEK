import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  // The port that src-tauri/tauri.conf.json expects.
  server: { port: 1420, strictPort: true },
  clearScreen: false,
});
