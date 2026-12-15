import {mountBinaryStudio} from './binary-studio.mjs';

const drawings = ['.diacraft','.vsdx','.odg'];
export function mount(host) {
  const studio = mountBinaryStudio(host, {
    name:'DiaCraft', extension:'.diacraft', openExtensions:drawings, saveExtensions:drawings,
    fileExport:{label:'Export SVG', title:'Export diagram', extension:'.svg',
      mime:'image/svg+xml', take:'export_drawing', direct:true},
  });
  if (host.session().public.kind === 'anonymous') {
    const hint = document.createElement('small');
    hint.textContent = 'Guest files are temporary. Save, then download from Files to keep a copy.';
    studio.element.querySelector('.binary-studio-tools').append(hint);
  }
  return studio;
}
