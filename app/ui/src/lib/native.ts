// Makes the webview behave like a desktop window rather than a web page, and turns on the
// window material (Mica / vibrancy) styling when the platform provides one.

import { commands } from './ipc/bindings';

const editable = (target: EventTarget | null): boolean =>
  target instanceof HTMLElement &&
  (target.isContentEditable || target.closest('input[type="text"], textarea') !== null);

function browserShortcut(e: KeyboardEvent): boolean {
  const key = e.key.toLowerCase();
  if (['f3', 'f5', 'f7', 'browserback', 'browserforward'].includes(key)) return true;
  if (e.altKey && (key === 'arrowleft' || key === 'arrowright')) return true;
  if (!(e.ctrlKey || e.metaKey)) return false;
  // reload, find, print, view source, downloads, zoom
  return ['r', 'f', 'g', 'p', 'u', 'j', '=', '+', '-', '0'].includes(key);
}

export function installNativeBehaviour(): void {
  document.addEventListener('contextmenu', (e) => {
    // Shift+right click still opens DevTools in development builds.
    if (editable(e.target) || (import.meta.env.DEV && e.shiftKey)) return;
    e.preventDefault();
  });
  document.addEventListener('keydown', (e) => browserShortcut(e) && e.preventDefault(), {
    capture: true,
  });
  document.addEventListener('wheel', (e) => e.ctrlKey && e.preventDefault(), { passive: false });
  document.addEventListener('dragstart', (e) => editable(e.target) || e.preventDefault());

  commands
    .windowMaterial()
    .then((on) => document.documentElement.classList.toggle('material', on))
    .catch(() => undefined);
}
