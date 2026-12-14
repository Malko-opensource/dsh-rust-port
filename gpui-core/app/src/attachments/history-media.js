import {FileTransfers} from './transfers.js';

// Standalone history has no session plugin scope. Use the installed transfer
// owner when present so drag tokens resolve across sources and drop targets.
export function historyMedia(context, reportFailure) {
  let local;
  const bridge=globalThis.dshDesktop;
  const actions={
    prepare(source,signal) {
      const service=context?.get('fileDrag');
      if(service) return service.actions.prepare(source,signal);
      local??=new FileTransfers(bridge?.protocolVersion===1?bridge.fileDrag:undefined,reportFailure);
      return local.prepare(source,signal);
    },
    reportFailure() {
      const service=context?.get('fileDrag');
      if(service) service.actions.reportFailure();
      else reportFailure();
    },
  };
  return {fileDrag:actions,dispose:()=>local?.dispose()};
}
