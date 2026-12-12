# Generador

> Lección [40 · Primer proyecto con Loco](../../loco/lecciones/40-primer-proyecto.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **generador** es un **comando que escribe código por ti**, con la estructura y en la carpeta que Loco espera:

```bash
cargo loco generate controller saludos
cargo loco generate model producto nombre:string precio:int
cargo loco generate scaffold mascota nombre:string especie:string
cargo loco generate worker reporte
cargo loco generate task limpiar
```

Crea los archivos, los registra donde haga falta (por ejemplo en `app.rs`) y añade sus tests. El resultado es código normal, que puedes leer y cambiar. Es el equivalente de `nest g` en NestJS.

## Ejemplos

```bash
cargo loco generate model producto nombre:string precio:int
cargo loco generate controller productos --api
cargo loco generate scaffold mascota nombre:string especie:string --api
cargo loco generate worker enviar_factura
```

## Para profundizar

Un generador es un comando de scaffolding que crea código fuente a partir de plantillas y **lo registra** en los puntos de integración del proyecto (rutas, módulos, `app.rs`), respetando las convenciones del framework.

- **Generadores de Loco**: `model`, `migration`, `controller`, `scaffold`, `worker`, `task`, `mailer`, `scheduler`, `deployment`, entre otros.
- **Tipos de campos**: `nombre:string`, `precio:int`, `activo:bool`, `user:references` (clave foránea); el sufijo `!` marca el campo como obligatorio, y `^` como único.
- **Criterio**: el código generado es un punto de partida que pasa a ser tuyo. Conviene revisarlo con `git diff` antes de seguir, porque no se regenera.
