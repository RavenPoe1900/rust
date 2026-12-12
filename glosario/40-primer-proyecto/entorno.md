# Entorno

> Lección [40 · Primer proyecto con Loco](../../loco/lecciones/40-primer-proyecto.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **entorno** es **la situación en la que corre la aplicación**, con su propia configuración:

| Entorno | Para qué | Configuración |
|---|---|---|
| `development` | programar en tu ordenador | `config/development.yaml` |
| `test` | ejecutar los tests | `config/test.yaml` |
| `production` | el servidor real | `config/production.yaml` |

Cada uno puede usar otra base de datos, otro nivel de detalle en los mensajes, otras claves... Se elige con `cargo loco start -e production` o con la variable `LOCO_ENV`. Por defecto es `development`. Equivale a `NODE_ENV` en Node.

## Ejemplos

```bash
cargo loco start                       # development (por defecto)
LOCO_ENV=production cargo loco start   # lee config/production.yaml
cargo test                             # usa config/test.yaml
```

## Para profundizar

El entorno (*environment*) identifica el contexto de despliegue de la aplicación (`development`, `test`, `production` o cualquier nombre propio) y determina qué archivo de configuración se carga: `config/<entorno>.yaml`.

- **Selección**: con la variable `LOCO_ENV` (o `RAILS_ENV`/`NODE_ENV` como alternativa) o con la opción `-e`. `cargo test` usa `test`.
- **Diferencias típicas**: base de datos, nivel de log, modo de los workers (en `test` suele ser `ForegroundBlocking`), *mailer* (en desarrollo, mailpit) y *secret* del JWT.
- **Secretos**: nunca se escriben en el YAML. Se inyectan como variables de entorno con `{{ get_env(name="...") }}`, siguiendo la metodología *Twelve-Factor App*.
