import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

export default defineConfig({
  // Sous-chemin de publication (ex. /Ramage/ sur GitHub Pages) ; « / » en local
  base: process.env.BASE_PATH ?? "/",
  plugins: [vue()],
  server: {
    port: 5173,
    // Nécessaire pour le hot-reload dans Docker sur Windows/macOS
    watch: { usePolling: true },
  },
});
