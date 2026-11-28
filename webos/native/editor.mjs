import init, * as editor from './engine.js';

try {
  const manifest = await fetch('./manifest.json');
  if (!manifest.ok) throw Error('DiaCraft could not read its asset manifest.');
  window.diacraftManifest = await manifest.text();
  window.diacraftWorkspace = true;
  await init();
  let revision = 0;
  window.wasmBindings = {
    workspace_ready:editor.workspace_ready,
    project_identity:() => String(editor.drawing_id()),
    project_dirty:editor.drawing_dirty,
    open_project(name,bytes) { editor.open_drawing(name,bytes); return true; },
    project_snapshot(path) { return {bytes:editor.snapshot(path.split('/').at(-1)),revision:String(++revision)}; },
    project_saved:token => token === String(revision) && editor.confirm_save(),
    cancel_file_request:editor.forget_snapshot,
    take_file_request:editor.take_workspace_action,
    export_drawing:() => ({name:'Diagram.svg',bytes:editor.drawing_svg()}),
  };
} catch (error) {
  const status = document.getElementById('diacraft_loading');
  status.dataset.startError = '';
  status.textContent = String(error);
}
