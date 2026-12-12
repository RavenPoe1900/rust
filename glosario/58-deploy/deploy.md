# Deploy

> Lección [58 · Deploy con Docker](../../loco/lecciones/58-deploy.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Desplegar** (*deploy*) es poner una aplicación en un **servidor** accesible desde internet para que funcione sin ti: con el programa compilado, sus archivos (`config/`, `assets/`), una base de datos real y los secretos de producción (claves, contraseñas) dados por variables de entorno. En Loco se usa `config/production.yaml` con `LOCO_ENV=production`.

## Ejemplos

```bash
cargo build --release
LOCO_ENV=production ./target/release/tienda-cli db migrate
LOCO_ENV=production ./target/release/tienda-cli start
```

## Para profundizar

El despliegue es el proceso de llevar una versión del software a un entorno de ejecución (staging o producción) de forma repetible y verificable. Incluye construir el artefacto, configurarlo, migrar la base de datos, ponerlo en marcha y comprobar que funciona.

- **Artefacto inmutable**: se construye una vez (binario o imagen) y se promociona entre entornos cambiando solo la configuración (*Twelve-Factor*: configuración en variables de entorno).
- **Migraciones**: se ejecutan antes de arrancar la nueva versión y deben ser compatibles con la versión anterior mientras convivan ambas.
- **Estrategias**: *rolling* (réplica a réplica), *blue/green* (dos entornos y cambio de tráfico) y *canary* (un porcentaje del tráfico primero).
- **Requisitos operativos**: *health checks* (`/_health`, `/_ping` en Loco), apagado ordenado (atender SIGTERM y terminar las peticiones en curso), logs estructurados, métricas y un plan de vuelta atrás (*rollback*).
