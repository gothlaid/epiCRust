import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  // Keep Rust errors visible in the `tauri dev` output.
  clearScreen: false,
  server: {
    port: 1420, // Must match devUrl in tauri.conf.json.
    strictPort: true,
    watch: { ignored: ["**/src-tauri/target/**"] },
  },
});
