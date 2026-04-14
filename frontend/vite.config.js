export default {
  server: {
    host: "127.0.0.1",
    port: 5173,
    proxy: {
      "/api": {
        target: "http://127.0.0.1:6688",
        changeOrigin: true,
        rewrite: (path) => path.replace(/^\/api/, ""),
      },
      "/events": {
        target: "http://127.0.0.1:6687",
        changeOrigin: true,
      },
    },
  },
};
