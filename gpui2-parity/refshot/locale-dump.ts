import { resolveDesktopLocale } from '../orig/apps/desktop/src/locale.ts'
process.stdout.write(JSON.stringify(resolveDesktopLocale(process.argv[2] ?? 'en')))
