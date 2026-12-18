import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: './e2e',
  use: {
    baseURL: 'http://127.0.0.1:4173',
    browserName: 'chromium',
    channel: 'chrome',
  },
  webServer: [
    {
      command: 'cargo run --manifest-path ../backend/Cargo.toml',
      url: 'http://127.0.0.1:3300/api/health',
      env: {
        HOST: '127.0.0.1',
        PORT: '3300',
        FRONTEND_ORIGIN: 'http://127.0.0.1:4173',
      },
      reuseExistingServer: false,
      timeout: 120_000,
    },
    {
      command: 'npm run dev -- --host 127.0.0.1 --port 4173 --strictPort',
      url: 'http://127.0.0.1:4173',
      env: {
        VITE_API_URL: 'http://127.0.0.1:3300',
      },
      reuseExistingServer: false,
      timeout: 120_000,
    },
  ],
});
