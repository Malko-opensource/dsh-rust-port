import { readFile } from 'node:fs/promises';
export function brandFontLicense() {
    return {
        name: 'dsh-brand-font-license',
        async generateBundle() {
            this.emitFile({
                type: 'asset',
                fileName: 'assets/fonts/Montserrat-OFL.txt',
                source: await readFile(new URL('./src/ported/packages/client/ui-theme/src/styles/Montserrat-OFL.txt', import.meta.url)),
            });
        },
    };
}
