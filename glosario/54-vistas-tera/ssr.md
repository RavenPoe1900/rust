# SSR

> Lección [54 · Vistas en el servidor con Tera](../../loco/lecciones/54-vistas-tera.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**SSR** (*server-side rendering*, renderizado en el servidor) significa que el **servidor** construye la página HTML completa con los datos y la envía lista para mostrar, en vez de enviar JSON para que el JavaScript del navegador la construya. Ventajas: primera carga rápida, un solo proyecto y los buscadores leen el contenido directamente. En Loco: `format::render().view(...)` con plantillas Tera.

## Ejemplos

```text
SSR:  navegador → GET /productos → servidor consulta BD y rellena plantilla → HTML listo
SPA:  navegador → descarga JS → GET /api/productos → JSON → JS construye el HTML
```

## Para profundizar

SSR (*Server-Side Rendering*) es el modelo en el que el servidor genera el HTML completo de cada página y el navegador lo muestra directamente, frente al modelo SPA (*Single Page Application*), en el que se descarga una aplicación JavaScript que pide JSON y construye la interfaz en el cliente.

- **Ventajas**: primera carga rápida (buen LCP), funciona sin JavaScript, SEO sencillo, menos complejidad (un solo lenguaje y sin una API separada para la propia interfaz) y estado centralizado en el servidor.
- **Inconvenientes**: interactividad limitada sin JavaScript adicional y una petición completa por cada navegación.
- **Enfoque híbrido** (*hypermedia-driven*): HTMX y Hotwire/Turbo añaden interactividad intercambiando fragmentos HTML generados en el servidor, sin escribir una SPA. Es el enfoque que siguen las lecciones de vistas y *live updates*.
