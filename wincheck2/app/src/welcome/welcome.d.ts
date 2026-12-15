import type { WelcomeApi } from './types.js';
declare global {
    interface Window {
        dshWelcome: WelcomeApi;
    }
}
