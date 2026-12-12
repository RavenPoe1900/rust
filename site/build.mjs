// Genera index.html (un solo archivo, funciona con doble clic y en Vercel)
// metiendo dentro toda la documentación del repo.
// Ejecutar desde la raíz del repo después de cambiar la documentación: `node site/build.mjs`
import { readFileSync, writeFileSync, existsSync, statSync } from 'node:fs';
import { posix } from 'node:path';

const titulo = (f) => (readFileSync(f, 'utf8').match(/^# (.+)$/m)?.[1] ?? f).trim();
const item = (f) => ({ path: f, title: titulo(f) });

// ---------- menú: las fases de la «Hoja de ruta» del README, con las lecciones que enlaza cada una ----------
const nav = [{ group: 'Empieza aquí', items: [item('README.md'), item('GLOSARIO.md')] }];
for (const [, fase, cuerpo] of readFileSync('README.md', 'utf8').matchAll(/^### (Fase .+)\n([\s\S]*?)(?=^##)/gm)) {
  const items = [...cuerpo.matchAll(/\]\(([^)\s#]+\.md)\)/g)].map((m) => m[1]).filter(existsSync).map(item);
  if (items.length) nav.push({ group: fase.replace(/\s*\(.*\)\s*$/, '').replace(' — ', ': '), items });
}

// ---------- archivos: los del menú + todo lo que enlazan (glosario, código…) ----------
const files = {};
const cola = nav.flatMap((g) => g.items.map((i) => i.path));
while (cola.length) {
  const f = cola.pop();
  if (f in files || f.startsWith('..') || !existsSync(f)) continue;
  if (statSync(f).isDirectory()) { cola.push(posix.join(f, 'README.md')); continue; }
  if (statSync(f).size > 300_000) continue;
  const texto = readFileSync(f, 'utf8');
  if (texto.includes('\0')) continue; // binario
  files[f] = texto;
  if (!f.endsWith('.md')) continue;
  for (const [, href] of texto.matchAll(/\]\(([^)\s]+)\)/g)) {
    if (/^([a-z]+:|#|\/)/i.test(href)) continue;
    cola.push(posix.normalize(posix.join(posix.dirname(f), decodeURIComponent(href.split('#')[0]))));
  }
}

const datos = JSON.stringify({ nav, files }).replace(/</g, '\\u003c');
const html = readFileSync('site/template.html', 'utf8').replace('__DATOS__', () => datos);
writeFileSync('index.html', html);
console.log(`index.html: ${Object.keys(files).length} archivos, ${(html.length / 1024).toFixed(0)} KB`);
