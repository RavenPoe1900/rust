# Plantilla

> Lección [50 · Mailers](../../loco/lecciones/50-mailers.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **plantilla** es un texto fijo con **huecos** que se rellenan con datos en el momento de usarla: `Hola {{ nombre }}` → `Hola Ana`. Sirve para correos y páginas HTML, donde casi todo es igual siempre y solo cambian algunos datos.

## Ejemplos

```text
src/mailers/auth/welcome/
  subject.t   →  ¡Bienvenido, {{ nombre }}!
  text.t      →  Hola {{ nombre }}, gracias por registrarte.
  html.t      →  <h1>Hola {{ nombre }}</h1><p>Gracias por registrarte.</p>
```

## Para profundizar

Una plantilla es un documento con marcadores y estructuras de control que un motor de plantillas procesa con un **contexto** de datos para producir texto final (HTML, texto plano, emails, configuración).

- **Separación de responsabilidades**: la presentación queda fuera del código Rust; los cambios de diseño no requieren tocar la lógica.
- **Escapado automático**: los valores se escapan según el contexto (HTML) para prevenir XSS. Desactivarlo (`| safe`) solo es aceptable con contenido de confianza.
- **Reutilización**: herencia (`{% extends "base.html" %}` con `{% block %}`), inclusiones (`{% include %}`) y macros.
- **Errores**: las variables inexistentes producen un error al renderizar, no al compilar. Conviene cubrir las plantillas críticas con tests.
