import {mountBinaryStudio} from './binary-studio.mjs';

const drawings = ['.diacraft','.vsdx','.odg'];
export function mount(host) {
  return mountBinaryStudio(host, {
    name:'DiaCraft', extension:'.diacraft', openExtensions:drawings, saveExtensions:drawings,
    fileExport:{label:'Export SVG', title:'Export diagram', extension:'.svg',
      mime:'image/svg+xml', take:'export_drawing', direct:true},
  });
}
