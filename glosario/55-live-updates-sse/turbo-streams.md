# Turbo Streams

> Lección [55 · Actualizaciones en vivo: Turbo Streams sobre SSE](../../loco/lecciones/55-live-updates-sse.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Los **Turbo Streams** son pequeños mensajes HTML con **órdenes sobre la página**: `<turbo-stream action="append" target="lista">` + un `<template>` con el contenido significa "añade esto al final del elemento con id `lista`". Acciones: `append`, `prepend`, `replace`, `update`, `before`, `after`, `remove`. La librería Turbo los aplica sola, sin escribir JavaScript. En Loco se crean con `TurboStream::append(...)`, etc.

## Ejemplos

```html
<turbo-stream action="append" target="lista-productos">
  <template>
    <li id="producto-7">Teclado — 45 €</li>
  </template>
</turbo-stream>
```

## Para profundizar

Turbo Streams (de Hotwire) es un formato y un protocolo para aplicar cambios incrementales al DOM a partir de fragmentos HTML enviados por el servidor. Cada mensaje es un elemento `<turbo-stream action="..." target="id">` con un `<template>` que contiene el HTML.

- **Acciones**: `append`, `prepend`, `replace`, `update`, `remove`, `before`, `after` y `refresh`.
- **Transportes**: como respuesta a un envío de formulario (`Content-Type: text/vnd.turbo-stream.html`) o en tiempo real por SSE o WebSocket (`<turbo-stream-source>` en la página).
- **Modelo**: el servidor sigue siendo la única fuente del HTML (reutiliza los mismos parciales que en el render inicial); el cliente no tiene lógica de interfaz propia.
- **Requisito**: los elementos destino necesitan `id` estables y únicos (`producto-7`).
