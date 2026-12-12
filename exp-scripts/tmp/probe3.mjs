const t = (label, p, i='a') => { try { const r = new RegExp(p).test(i); console.log(label, 'ok', r) } catch (e) { console.log(label, e.constructor.name, e.message.slice(-50)) } }
for (const d of [1000, 5000, 10000, 20000, 30000]) t('cap'+d, '('.repeat(d)+'a'+')'.repeat(d))
for (const d of [1000, 5000, 10000, 20000]) t('look'+d, '(?='.repeat(d)+'a'+')'.repeat(d))
for (const d of [1000, 5000, 10000, 20000, 100000]) t('nc'+d, '(?:'.repeat(d)+'a'+')'.repeat(d))
t('empty30000', '('.repeat(30000)+')'.repeat(30000), '')
t('empty65535', '('.repeat(65535)+')'.repeat(65535), '')
t('empty65534seq', '()'.repeat(65535), '')
t('empty65536seq', '()'.repeat(65536), '')
