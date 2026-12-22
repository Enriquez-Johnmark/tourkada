import { defineConfig, devices } from '@playwright/test';

/** Started by scripts/check-browser.sh, which runs the app with fresh sample data. */
export default defineConfig({
    testDir: 'tests/browser',
    outputDir: 'test-results/browser',
    forbidOnly: true,
    // The tests share one database, and the phone's tests need what the setup saved...
    workers: 1,
    timeout: 60_000,
    reporter: 'list',
    use: {
        baseURL: process.env.BROWSER_URL,
        screenshot: 'only-on-failure',
        actionTimeout: 10_000,
    },
    projects: [
        { name: 'sign-in', testMatch: 'sign-in.setup.ts' },
        {
            name: 'desktop',
            testIgnore: 'every-page.spec.ts',
            use: devices['Desktop Chrome'],
            dependencies: ['sign-in'],
        },
        {
            name: 'phone',
            testIgnore: 'every-page.spec.ts',
            use: { ...devices['Desktop Chrome'], viewport: { width: 390, height: 844 }, hasTouch: true },
            dependencies: ['sign-in'],
        },
        { name: 'every-page', testMatch: 'every-page.spec.ts', dependencies: ['desktop', 'phone'] },
    ],
});
