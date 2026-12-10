import { defineConfig, loadEnv } from "vite";

export default defineConfig(({ mode }) => {
  // Dieselbe Adresse wie das Backend verwenden (Umgebung vor `backend/.env`).
  const { BIND_ADDR = "127.0.0.1:3000" } = loadEnv(mode, "../backend", "BIND_ADDR");

  return {
    server: {
      proxy: { "/api": `http://${BIND_ADDR}` },
    },
  };
});
