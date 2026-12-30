import { resolve } from 'path'
import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import { VitePWA } from 'vite-plugin-pwa'
// https://vitejs.dev/config/
export default defineConfig({
  base: '__BASE_URL__', // => import.meta.env.BASE_URL == "/__BASE_URL__"
                        // => html src="/__BASE_URL__/"
  plugins: [
    vue(),
    VitePWA({
      srcDir: 'src/worker', // 指定 Service Worker 位置
      filename: 'serviceWorker.ts', // Service Worker 檔案名稱
      strategies: 'injectManifest', // 使用 injectManifest，不啟用 PWA
      /* injectRegister: false, // 不自動註冊 Service Worker */
      manifest: false, // 不啟用 Web App Manifest
      injectManifest: {
        injectionPoint: undefined // 不插入預快取清單
      },
      devOptions: {
        enabled: true, // 在開發模式啟用 Service Worker
        type: 'module' // 如果你的 SW 內有 import，要設為 "module"
      }
    })
  ],
  resolve: {
    alias: {
      '@': resolve(__dirname, 'src'),
      '@Menu': resolve(__dirname, 'src/components/Menu'),
      '@worker': resolve(__dirname, 'src/worker'),
      '@utils': resolve(__dirname, 'src/script/utils'),
      '@type': resolve(__dirname, 'src/type'),
      path: 'path-browserify' // upath 需要使用 path-browserify 作為 path 模組
    }
  },
  build: {
    rollupOptions: {
      input: {
        app: './index.html' // Entry point
      }
    },
    chunkSizeWarningLimit: 1000 // Increase warning limit to 1MB if warnings are acceptable
  },
  server: {
    proxy: {
      '/__BASE_URL__/json': {
        target: 'http://127.0.0.1:5673',
        changeOrigin: true
      },
      '/__BASE_URL__/assets': {
        target: 'http://127.0.0.1:5673',
        changeOrigin: true
      },
      '/__BASE_URL__/put': {
        target: 'http://127.0.0.1:5673',
        changeOrigin: true
      },
      '/__BASE_URL__/delete': {
        target: 'http://127.0.0.1:5673',
        changeOrigin: true
      },
      '/__BASE_URL__/edit_album': {
        target: 'http://127.0.0.1:5673',
        changeOrigin: true
      },
      '/__BASE_URL__/edit_sync_path': {
        target: 'http://127.0.0.1:5673',
        changeOrigin: true
      },
      '/__BASE_URL__/edit_priority_list': {
        target: 'http://127.0.0.1:5673',
        changeOrigin: true
      },
      '/__BASE_URL__/import_path': {
        target: 'http://127.0.0.1:5673',
        changeOrigin: true
      },
      '/__BASE_URL__/upload': {
        target: 'http://127.0.0.1:5673',
        changeOrigin: true,
        bypass: (request) => {
          if (
            (request.method === 'GET' || request.method === 'HEAD') &&
            request.headers.accept?.includes('text/html') === true
          ) {
            return '/index.html'
          }
        }
      },
      '/__BASE_URL__/create_album': {
        target: 'http://127.0.0.1:5673',
        changeOrigin: true
      },
      '/__BASE_URL__/query': {
        target: 'http://127.0.0.1:5673',
        changeOrigin: true
      },
      '/__BASE_URL__/get': {
        target: 'http://127.0.0.1:5673',
        changeOrigin: true
      },
      '/__BASE_URL__/post': {
        target: 'http://127.0.0.1:5673',
        changeOrigin: true
      },
      '/__BASE_URL__/object': {
        target: 'http://127.0.0.1:5673',
        changeOrigin: true
      }
    }
  }
})
