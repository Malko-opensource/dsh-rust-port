import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';
import {verifyUpdaterInput} from './desktop-release-eligibility.mjs';

const base='upstream/reference-packages/electron-updater-6.8.9/';
export const providerInput=base+'Provider.js',nsisInput=base+'NsisUpdater.js';
export const downloadTarget='desktop/src/update_download_contract.rs';

export function downloadContract(provider,nsis){
  const text=provider.toString().replace(/\s+/gu,' '),native=nsis.toString().replace(/\s+/gu,' ');
  const ext=native.match(/findFile\)\(provider\.resolveFiles\(downloadUpdateOptions\.updateInfoAndProvider\.info\), "([a-z]+)"\)/u);
  if(!ext||!text.includes('it.url.pathname.toLowerCase().endsWith(`.${extension.toLowerCase()}`)')||
    !text.includes('[it.url.pathname, it.info.url].some(n => n.includes(process.arch))')||
    !text.includes('if (fileInfo.sha2 == null && fileInfo.sha512 == null)')||
    !text.includes('url: updateInfo.path, sha2: updateInfo.sha2, sha512: updateInfo.sha512')||
    !native.includes('await this.httpExecutor.download(fileInfo.url, destinationFile, downloadOptions); } const signatureVerificationStatus = await this.verifySignature(destinationFile)')||
    !native.includes('this.configOnDisk.value).publisherName'))throw Error('Unsupported NSIS download selection or signature rules');
  const install=native.match(/const args = \["([^"]+)"\]; if \(options\.isSilent\) \{ args\.push\("([^"]+)"\); \} if \(options\.isForceRunAfter\) \{ args\.push\("([^"]+)"\); \}/u);
  if(!install)throw Error('Unsupported NSIS installer arguments');
  return '// Generated from the pinned updater Provider and NSIS adapter.\npub(super) const EXTENSION: &str = '+rustString(ext[1])+';\n'
    +'#[cfg(windows)]\npub(super) const INSTALL_ARGS: [&str; 3] = ['+install.slice(1).map(rustString).join(', ')+'];\n';
}

export function verifyDownloadInputs(appUpdater,provider,nsis,lock){
  verifyUpdaterInput(appUpdater,lock);
  const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
  if(sha(provider)!=='48601c5ceb7aaaeec096b84186a1155964128e64bbe8c009dd2d9cb9afccda37'||
     sha(nsis)!=='31f36b4ef5cadd35a93df91d9454aa70044e41c0e6b4c799783dca4302cd03b6')throw Error('Unexpected updater Provider or NSIS source');
  return downloadContract(provider,nsis);
}
